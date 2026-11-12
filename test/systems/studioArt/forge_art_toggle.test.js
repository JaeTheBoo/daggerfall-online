// The forge's art, worn unless the player turns it off (systems/features.js `forge-art`, the `forgeArt` pref): the
// studio's install leaves out the forge's weapons, held pictures, bows and the bodies' layer strips when it is off, and
// keeps everything else the studio holds.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { writePng, readPng } from '../../../tools/pngIO.mjs';
import {
  installStudioArt, forgeWeaponPicture, forgeArtOn, isForgeCharacterArt, studioUrl, STUDIO_INDEX, _resetStudioArt,
} from '../../../src/systems/studioArt/studioArt.js';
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

test('FORGE-ART: the forge\'s art of weapons and people is what the switch takes; a monster\'s renders and other art stay', () => {
  for (const path of ['forge/WEAPON04/WEAPON04.CIF_1-2.png', 'forge/held/112359_0-2_Torch.png', 'forge/bows/lb9.png', 'forge/layers/male/body_walk.png']) {
    assert.equal(isForgeCharacterArt(path), true, path);
  }
  for (const path of ['forge/255/255_0-0.png', 'someartist/TEXTURE.001_0-0.png', 'forge']) assert.equal(isForgeCharacterArt(path), false, path);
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
