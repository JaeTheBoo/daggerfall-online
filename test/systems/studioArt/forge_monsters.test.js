// The forge's monster pictures (src/systems/studioArt/forgeMonsters.js): off, every monster keeps Daggerfall's own
// sprite until a modeler's art is in; the class foes the forge's bodies are wear its looks either way.
//
//   FM1  the monster archives: every foe's below the class foes' ids, none of a class foe's, and every forge folder
//        named for a monster's archive is one, so the switch covers it
//   FM2  off: the install wears no forge picture of a monster, but an artist's picture of one and a forge picture of a
//        class archive are worn
//   FM3  on: the forge's monster pictures are worn
//   FM4  off: a made model's monster (the werewolf, the wereboar) is worn all the same, its own moves with it
//
// The pictures are the test's own, written as PNG by tools/pngIO.mjs: no game data (Port-Doctrine).
import '../../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readdirSync } from 'node:fs';
import { join, dirname } from 'node:path';
import { fileURLToPath } from 'node:url';
import { writePng, readPng } from '../../../tools/pngIO.mjs';
import { setValue } from '../../../src/systems/settings/settings.js';
import { clearVendorTextures, clearTextureReplacements, setBundleTextures, hasTextureReplacement } from '../../../src/systems/textureReplacement.js';
import { installStudioArt, studioWorn, studioUrl, _resetStudioArt, STUDIO_INDEX, FORGE_FOLDER } from '../../../src/systems/studioArt/studioArt.js';
import {
  MONSTER_ARCHIVES, MADE_MONSTER_ARCHIVES, isMonsterArchive, isMadeMonsterArchive, forgeMonstersWorn, setForgeMonstersWorn,
} from '../../../src/systems/studioArt/forgeMonsters.js';
import { ENEMY_BASICS, isClassEnemyId } from '../../../src/characters/enemy/enemyBasics.js';

const root = join(dirname(fileURLToPath(import.meta.url)), '../../..');
const decode = async (bytes) => readPng(bytes);
const picture = () => writePng({ width: 2, height: 2, data: new Uint8Array(16).fill(200) });
/** A served studio: `files` its paths, each listed and served as a picture. */
function served(files) {
  const bytes = picture();
  return async (url) => {
    if (url === studioUrl(STUDIO_INDEX)) return new Response(JSON.stringify({ studio: 1, files }), { status: 200 });
    if (files.some((p) => url === studioUrl(p))) return new Response(Uint8Array.from(bytes), { status: 200 });
    return new Response('<!doctype html>not here', { status: 404 });
  };
}
function reset() {
  _resetStudioArt(); clearVendorTextures(); clearTextureReplacements(); setBundleTextures([]);
  setValue('Enhancements', 'AssetInjection', 'True');
}
const RAT = 255, LAMIA = 297, ARCHER = 482;
const LISTED = [`${FORGE_FOLDER}/${RAT}/${RAT}_0-0.png`, `${FORGE_FOLDER}/${LAMIA}/${LAMIA}_2-1.png`,
  `${FORGE_FOLDER}/${ARCHER}/${ARCHER}_0-0.png`, `trashBattery/${RAT}_1-0.png`];

test('FM1: the monster archives - every foe\'s below the class ids, no class foe\'s, and every forge folder of a monster\'s', () => {
  for (const [id, b] of Object.entries(ENEMY_BASICS)) {
    if (!(b.maleTexture > 0)) continue;
    assert.equal(isMonsterArchive(b.maleTexture), !isClassEnemyId(Number(id)), `foe ${id}'s archive ${b.maleTexture}`);
  }
  for (const a of [RAT, LAMIA, 289, 295]) assert.ok(isMonsterArchive(a), `archive ${a} a monster's`);
  for (const a of [399, 481, 482, 485, 486, 487, 488]) assert.ok(!isMonsterArchive(a), `archive ${a} a class foe's`);
  const forged = readdirSync(join(root, 'public/art/studio', FORGE_FOLDER)).filter((d) => /^\d+$/.test(d)).map(Number);
  const monsters = forged.filter((a) => a < 399);
  assert.ok(monsters.length > 0, 'the forge has monster folders to switch');
  for (const a of monsters) assert.ok(MONSTER_ARCHIVES.has(a), `forge/${a} is a monster's archive`);
});

test('FM2: off - no forge picture of a monster is worn; an artist\'s of one and the forge\'s of a class archive are', async () => {
  reset();
  try {
    assert.equal(forgeMonstersWorn(), false, 'off unless a local build asks for it');
    await installStudioArt({ fetch: served(LISTED), decode });
    assert.deepEqual(studioWorn().map((e) => e.key).sort(), [`${RAT}_1-0`, `${ARCHER}_0-0`]);
    assert.equal(hasTextureReplacement(RAT, 0), false, 'the rat drawn as Daggerfall draws it');
    assert.equal(hasTextureReplacement(LAMIA, 2, 1), false, 'the lamia too');
    assert.equal(hasTextureReplacement(RAT, 1), true, 'an artist\'s picture of a monster is worn');
    assert.equal(hasTextureReplacement(ARCHER, 0), true, 'a class foe wears the forge\'s');
  } finally { reset(); }
});

test('FM3: on - the forge\'s monster pictures are worn', async () => {
  reset();
  setForgeMonstersWorn(true);
  try {
    await installStudioArt({ fetch: served(LISTED), decode });
    assert.equal(studioWorn().length, LISTED.length);
    assert.equal(hasTextureReplacement(RAT, 0), true);
    assert.equal(hasTextureReplacement(LAMIA, 2, 1), true);
  } finally { setForgeMonstersWorn(false); reset(); }
});

test('FM4: off - a made model\'s monster is worn all the same, and its own moves with it', async () => {
  reset();
  const WEREWOLF = 264, OWN = 39264;
  const files = [...LISTED, `${FORGE_FOLDER}/${WEREWOLF}/${WEREWOLF}_0-0.png`, `${FORGE_FOLDER}/${OWN}/${OWN}_40-0.png`];
  try {
    assert.deepEqual([...MADE_MONSTER_ARCHIVES].sort(), [264, 269], 'the werewolf and the wereboar');
    assert.ok([...MADE_MONSTER_ARCHIVES].every(isMonsterArchive), 'each is a monster\'s archive');
    assert.equal(isMadeMonsterArchive(RAT), false);
    await installStudioArt({ fetch: served(files), decode });
    assert.equal(hasTextureReplacement(WEREWOLF, 0), true, 'the werewolf wears the made model');
    assert.equal(hasTextureReplacement(RAT, 0), false, 'the rat still Daggerfall\'s');
    assert.ok(studioWorn().some((e) => e.archive === OWN && e.record === 40), 'its sprint is worn');
  } finally { reset(); }
});
