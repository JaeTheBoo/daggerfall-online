// The forge's art, worn unless the player turns it off (systems/features.js `forge-art`, the `forgeArt` pref): the
// studio's install leaves out the forge's weapons, held pictures, bows, the bodies' layer strips, the doll's pictures,
// the torches, the cart's horse, the hip lantern and the quiver when it is off, and keeps everything else the studio
// holds.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { writePng, readPng } from '../../../tools/pngIO.mjs';
import {
  installStudioArt, forgeWeaponPicture, forgeLanternPicture, forgeArtOn, isForgeCharacterArt, studioUrl, STUDIO_INDEX, _resetStudioArt,
} from '../../../src/systems/studioArt/studioArt.js';
import { dollAsk } from '../../../src/systems/studioArt/forgeDollAsk.js';
import { ARMOR_MATERIAL } from '../../../src/systems/armorMaterials.js';
import { DYE_COLORS } from '../../../src/characters/dyes.js';
import { QUIVER_PICTURES } from '../../../src/systems/studioArt/forgeOwnPictures.js';
import { getPref, setPref } from '../../../src/systems/uiPrefs.js';
import { FEATURES } from '../../../src/systems/features.js';

const FRAME = 'forge/WEAPON04/WEAPON04.CIF_1-2_Iron.png';
const tiny = () => writePng({ width: 2, height: 2, data: new Uint8Array(16).fill(200) });

async function install() {
  _resetStudioArt();
  const files = [FRAME];
  const fetch = async (url) => {
    if (url === studioUrl(STUDIO_INDEX)) return new Response(JSON.stringify({ studio: 1, files }), { status: 200 });
    return url === studioUrl(FRAME) ? new Response(Uint8Array.from(tiny()), { status: 200 }) : new Response('', { status: 404 });
  };
  await installStudioArt({ fetch, decode: async (b) => readPng(b) });
  return forgeWeaponPicture('WEAPON04.CIF', 1, 2, 'Iron');
}

test('FORGE-ART: the row is the player\'s own switch, on unless turned off', () => {
  const row = FEATURES.find((f) => f.id === 'forge-art');
  assert.ok(row, 'a features row');
  assert.deepEqual([row.control.store, row.control.key, row.control.initial, row.control.online], ['prefs', 'forgeArt', true, 'player']);
  assert.equal(getPref('forgeArt'), true, 'on by default');
  assert.equal(forgeArtOn(), true);
});

test('FORGE-ART: the forge\'s art of weapons, people, horses and tools is what the switch takes; a monster\'s renders and other art stay (mutants: the doll, the torches, the horse, the lantern or the quiver left on)', () => {
  for (const path of ['forge/WEAPON04/WEAPON04.CIF_1-2.png', 'forge/held/112359_0-2_Torch.png', 'forge/bows/lb9.png', 'forge/layers/male/body_walk.png',
    'forge/doll/251_27-0_Leather.png', 'forge/torches/112358_0-0.png', 'forge/horse/Walk.0-1.png', 'forge/lantern/lantern.png', QUIVER_PICTURES.arrows]) {
    assert.equal(isForgeCharacterArt(path), true, path);
  }
  for (const path of ['forge/255/255_0-0.png', 'someartist/TEXTURE.001_0-0.png', 'forge', 'someartist/doll/251_27-0.png']) assert.equal(isForgeCharacterArt(path), false, path);
});

test('FORGE-ART: switched off, the doll asks a leather piece by its dye as Daggerfall does, never the forge\'s set name, and the hip lantern has no forged sheet; on, both are the forge\'s (mutant: the doll and the lantern left out of the switch)', async () => {
  const DOLL = 'forge/doll/251_27-0_Leather.png', LANTERN = 'forge/lantern/lantern.png';
  const serve = async () => {
    _resetStudioArt();
    const files = [DOLL, LANTERN];
    const fetch = async (url) => {
      if (url === studioUrl(STUDIO_INDEX)) return new Response(JSON.stringify({ studio: 1, files }), { status: 200 });
      return files.some((f) => url === studioUrl(f)) ? new Response(Uint8Array.from(tiny()), { status: 200 }) : new Response('', { status: 404 });
    };
    await installStudioArt({ fetch, decode: async (b) => readPng(b) });
  };
  const leather = { group: 'Armor', material: ARMOR_MATERIAL.Leather };
  try {
    setPref('forgeArt', false);
    await serve();
    assert.equal(dollAsk(leather, 251, 27, DYE_COLORS.Silver), DYE_COLORS.Silver, 'off: the dye, as Daggerfall asks');
    assert.equal(await forgeLanternPicture(), null, 'off: no forged lantern - Daggerfall\'s picture stands in');
    setPref('forgeArt', true);
    await serve();
    assert.equal(dollAsk(leather, 251, 27, DYE_COLORS.Silver), 'Leather', 'on: the forge\'s leather piece');
    assert.ok(await forgeLanternPicture(), 'on: the forged sheet');
  } finally {
    setPref('forgeArt', true);
    _resetStudioArt();
  }
});

test('FORGE-ART: switched off, the install wears none of the forge\'s weapon frames; on, it wears them (mutant: the switch unread)', async () => {
  try {
    setPref('forgeArt', false);
    assert.equal(await install(), null, 'off: no forge frame');
    setPref('forgeArt', true);
    const pic = await install();
    assert.ok(pic && pic.width === 2, 'on: the forge frame');
  } finally {
    setPref('forgeArt', true);
    _resetStudioArt();
  }
});

test('FORGE-ART: a class archive is the forge\'s picture only with the art on and none of the player\'s own art or a mod\'s over it, so no aura piece or cape is placed by the forge\'s points on Daggerfall\'s picture; a dressed look\'s archive is always the forge\'s (mutants: the switch or the cover unread)', async () => {
  const { isForgeArchive, forgeFramePoints, forgePointsTable, addForgeArchive } = await import('../../../src/systems/studioArt/forgePoints.js');
  const { forgeMovesArchive, DRESSED_ARCHIVE } = await import('../../../src/systems/studioArt/forgeMoves.js');
  const { setPlayerReplacements } = await import('../../../src/systems/textureReplacement.js');
  const { _resetForgeYields } = await import('../../../src/systems/studioArt/forgeYields.js');
  const LOOKS = (await import('../../../src/systems/studioArt/forgeLooks.json', { with: { type: 'json' } })).default;
  const MALE = (await import('../../../src/systems/studioArt/forgePoints-male.json', { with: { type: 'json' } })).default;
  forgePointsTable('male', () => MALE);
  await new Promise((r) => setTimeout(r, 0));
  const base = Number(Object.entries(LOOKS.looks).find(([, look]) => look.body === 'male')[0]);
  const points = () => forgeFramePoints(base, 0, 0, 0.8);
  try {
    assert.equal(isForgeArchive(base), true, 'on: the forge draws it');
    assert.equal(isForgeArchive(forgeMovesArchive(base)), true, 'and its own moves');
    assert.ok(points(), 'its points');
    setPref('forgeArt', false);
    assert.equal(isForgeArchive(base), false, 'off: Daggerfall\'s picture');
    assert.equal(isForgeArchive(forgeMovesArchive(base)), false);
    assert.equal(points(), null, 'no points on Daggerfall\'s picture');
    const dressed = DRESSED_ARCHIVE + 2 * 4000;
    addForgeArchive(dressed, LOOKS.looks[base], false);
    assert.equal(isForgeArchive(dressed), true, 'a dressed look is the forge\'s whatever the switch');
    setPref('forgeArt', true);
    setPlayerReplacements([{ archive: base, record: 3, frame: 0, stamp: 1, load: async () => new Uint8Array(1) }]);
    _resetForgeYields();
    assert.equal(isForgeArchive(base), false, 'the player\'s own art over it: theirs');
    assert.equal(points(), null);
  } finally {
    setPref('forgeArt', true);
    setPlayerReplacements([]);
    _resetForgeYields();
  }
});
