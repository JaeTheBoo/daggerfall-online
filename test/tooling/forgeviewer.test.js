// The forge viewer's game half (tools/forgeViewer/kit.js): it offers everything the game dresses a person in, lists
// every record a look plays, and composes each frame exactly as the game does, a hidden layer only left out.
import '../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import * as K from '../../tools/forgeViewer/kit.js';
import { SHEATH_OF_TEMPLATE, GARMENTS_OF_TEMPLATE } from '../../src/systems/studioArt/forgeWardrobe.js';
import { SLOT_RULES } from '../../src/characters/equipRules.js';
import { composeRecord, forgeLayerPaths, PART } from '../../src/systems/studioArt/forgeLayers.js';
import { artListing } from '../../scripts/artIndex.mjs';
import { choiceOfHash, hashOfChoice } from '../../tools/forgeViewer/address.js';

/** A stand-in studio: every strip the index names, a block of one grey a layer around the root of each cell, the body's
 *  lowest rows its feet, so a hidden layer and the ground line can be read off a frame. */
const shade = (layer) => 40 + ([...layer].reduce((sum, ch) => sum + ch.charCodeAt(0), 0) % 180);
function fakeStudio() {
  return (path) => {
    const at = K.forgeLayerFile(path);
    if (!at) return Promise.resolve(null);
    const { cell: [w, hgt], root } = K.layerCellOf(K.LOOKS, at.body, at.layer, at.anim);
    const frames = K.LOOKS.bodies[at.body].anims[at.anim].frames;
    const width = w * frames, height = hgt * 5, data = new Uint8Array(width * height * 4);
    const body = at.layer === 'body';
    for (let view = 0; view < 5; view++) {
      for (let f = 0; f < frames; f++) {
        for (let y = root[1] - (body ? 40 : 30); y <= root[1] - (body ? 0 : 10); y++) {
          for (let x = root[0] - (body ? 8 : 5); x <= root[0] + (body ? 8 : 5); x++) {
            if (x < 0 || y < 0 || x >= w || y >= hgt) continue;
            const i = ((view * hgt + y) * width + f * w + x) * 4;
            if (at.depth) data.set([0, body ? 200 : 100, body && y > root[1] - 3 ? PART.footL : PART.torso, 255], i);
            else data.set([shade(at.layer), shade(at.layer), shade(at.layer), 255], i);
          }
        }
      }
    }
    return Promise.resolve({ width, height, data });
  };
}

test('FV1: the viewer offers every weapon the game holds, in every metal, and each gives a person a look', () => {
  const offered = new Set(K.WEAPONS.map((w) => w.templateIndex));
  for (const t of [...Object.keys(SHEATH_OF_TEMPLATE).map(Number), 124, 125, 126]) assert.ok(offered.has(t), `weapon ${t} is not offered`);
  for (const gender of ['male', 'female']) {
    for (const weapon of K.WEAPONS) {
      for (const { material } of weapon.materials) {
        const look = K.personLook(gender, K.slotsOf({ right: { templateIndex: weapon.templateIndex, material } }));
        assert.ok(look?.records.length, `${gender} ${weapon.name} ${material}: no look`);
      }
    }
  }
  for (const shield of K.SHIELDS) assert.equal(shield.materials.length, 12, `${shield.name}: leather, chain and ten metals`);
  assert.ok(K.ARMOUR_SETS.some((s) => s.set === 'Knights'), 'the guilds\' own armour is offered');
});

test('FV2: every garment is offered in its own sex\'s list, in the slot its rule names, with every cut', () => {
  for (const [t, cuts] of Object.entries(GARMENTS_OF_TEMPLATE)) {
    const female = Number(t) >= 182;
    const slot = SLOT_RULES[female ? 'WomensClothing' : 'MensClothing'][t]?.slot ?? 'Cloak1';
    const garment = K.CLOTHING[female ? 'female' : 'male'][slot]?.find((g) => g.templateIndex === Number(t));
    assert.ok(garment, `template ${t} is not offered in ${slot}`);
    assert.equal(garment.variants.length, cuts.length, `template ${t}: every cut`);
    assert.ok(K.CLOTHING_SLOTS.includes(slot), `${slot} is a slot the page lists`);
  }
  assert.deepEqual(K.DYES.map((d) => d.value), [0, 1, 2, 3, 4, 5, 6, 7, 8, 9], 'the ten clothing dyes, each once');
});

test('FV3: a look\'s plays are its records and its own moves; a class look adds the instruments it plays; a rider only rides', () => {
  const look = K.personLook('male', K.slotsOf({ right: { templateIndex: 120, material: 0 }, left: { templateIndex: 111, material: 0x0200 } }));
  const plays = K.playsOf(look, 'person');
  assert.equal(plays.filter((p) => p.how === 'class').length, look.records.length);
  assert.equal(plays.filter((p) => p.how === 'own').length, look.own.length);
  assert.ok(plays.some((p) => p.anim === 'block'), 'a shield adds the block');
  const rider = K.personLook('female', K.slotsOf({}), { mounted: true, coat: K.horseCode({ coat: 2 }) });
  assert.deepEqual([...new Set(K.playsOf(rider, 'person').map((p) => p.anim))].sort(), ['horsegallop', 'horseidle', 'horsewalk']);
  assert.equal(K.CLASS_LOOKS.length, Object.keys(K.LOOKS.looks).length, 'every class look is listed');
  const bard = K.CLASS_LOOKS.find((c) => K.playsOf(K.classLook(c.archive), 'class').some((p) => p.how === 'playing'));
  assert.ok(bard, 'some class look plays an instrument');
  const archer = K.CLASS_LOOKS.find((c) => K.classHoldings(c.archive).some((x) => x.layer.startsWith('crossbow_')));
  assert.ok(archer, 'a class look that draws the bow may hold each crossbow');
  const towns = K.townsLook({ role: 'commoner', female: true, child: true, race: 'breton', seed: 3, pose: 'idle' });
  assert.equal(towns.body, 'girl');
  assert.equal(K.playsOf(towns, 'standing').length, 5);
});

test('FV4: a frame is the game\'s own; a hidden layer is left out and the canvas and the ground line stay', async () => {
  const strip = fakeStudio();
  const look = K.personLook('male', K.slotsOf({ right: { templateIndex: 120, material: 0 }, armour: { ChestArmor: { material: 0x0201 } } }));
  const plays = K.playsOf(look, 'person');
  const walk = plays.find((p) => p.how === 'class' && p.anim === 'walk');
  const mine = await K.playPicture(look, walk, 1, strip);
  const game = await composeRecord(look, look.base, walk.index, walk.rec, walk.rec.keys?.[1] ?? 1, strip);
  assert.equal(mine.width, game.width);
  assert.deepEqual([...mine.data], [...game.data], 'the viewer\'s frame is the game\'s');
  const gear = K.layersInPlay(look, walk).filter((layer) => layer !== 'body');
  assert.ok(gear.includes('cuirass_steel') && gear.includes('sword_iron'));
  const bare = await K.playPicture(look, walk, 1, strip, new Set(gear));
  assert.deepEqual([bare.width, bare.height], [mine.width, mine.height], 'the canvas stays');
  const shades = new Set();
  for (let i = 0; i < bare.width * bare.height; i++) if (bare.data[i * 4 + 3]) shades.add(bare.data[i * 4]);
  assert.deepEqual([...shades], [shade('body')], 'only the body is left');
  const ghost = await K.playPicture(look, walk, 1, strip, new Set(['body']));
  const lowest = (pic) => {
    for (let y = pic.height - 1; y >= 0; y--) for (let x = 0; x < pic.width; x++) if (pic.data[(y * pic.width + x) * 4 + 3]) return y;
    return -1;
  };
  assert.equal(lowest(mine), mine.height - 1, 'the feet stand on the canvas\'s bottom row');
  assert.ok(lowest(ghost) >= 0 && lowest(ghost) < lowest(mine), 'with the body hidden the gear is left');
  for (let i = 0; i < ghost.width * ghost.height; i++) {
    if (ghost.data[i * 4 + 3]) assert.equal(ghost.data[i * 4], mine.data[i * 4], 'the gear stands where it stood');
  }
  const worn = plays.find((p) => p.how === 'own' && p.worn && p.rec.record != null);
  assert.ok(await K.playPicture(look, worn, 0, strip), 'a worn move on its class record\'s canvas');
  const fall = plays.find((p) => p.how === 'own' && p.anim === 'death');
  assert.ok(await K.playPicture(look, fall, 0, strip), 'a fall on its own cell');
});

test('FV5: the studio is read by folder, record, frame and make; the layer strips are left to the layers tab', () => {
  const folders = K.studioFolders(['forge/WEAPON04/WEAPON04.CIF_2-3.png', 'forge/WEAPON04/WEAPON04.CIF_2-3_wear.png',
    'forge/WEAPON04/WEAPON04.CIF_2-0_Left.png', 'forge/lantern/lantern.png', 'forge/layers/male/body_walk.png']);
  assert.deepEqual(Object.keys(folders).sort(), ['forge/WEAPON04', 'forge/lantern']);
  const rec = folders['forge/WEAPON04'].records['WEAPON04.CIF 2'];
  assert.deepEqual([...rec.makes].sort(), ['', 'Left', 'wear']);
  assert.equal(rec.frames.get('3|wear'), 'forge/WEAPON04/WEAPON04.CIF_2-3_wear.png');
  assert.deepEqual(folders['forge/lantern'].pictures, ['forge/lantern/lantern.png']);
  assert.deepEqual(K.frameName('WEAPON04.CIF_0-12_Iron.png'), { name: 'WEAPON04.CIF', record: 0, frame: 12, make: 'Iron' });
});

test('FV6: a look is reported whole only with every strip it stacks listed', () => {
  const look = K.personLook('male', K.slotsOf({ right: { templateIndex: 120, material: 0 } }));
  const all = new Set(forgeLayerPaths(K.LOOKS));
  assert.equal(K.missingOf(look, 'person', all).whole, true);
  all.delete(K.layerPath('male', 'body', 'walk'));
  const { missing, whole } = K.missingOf(look, 'person', all);
  assert.equal(whole, false);
  assert.ok(missing.includes('body in walk (not listed)'), missing.join(', '));
});

test('FV7: a look is whole by the game\'s own rule for its kind, and the townsfolk take only the poses the placed people take', () => {
  const all = new Set(forgeLayerPaths(K.LOOKS));
  const mage = K.CLASS_LOOKS.find((c) => c.weapon === 'staff');
  const look = K.classLook(mage.archive, K.classHoldings(mage.archive)[0]);
  assert.ok(look.gear.includes('spark'), 'the staff\'s spark rides in the look');
  assert.deepEqual(K.missingOf(look, 'class', all), { missing: [], whole: true }, 'the spark drawn in the spell alone is by design');
  const used = new Set(Object.values(K.LOOKS.people).flatMap((recs) => Object.values(recs).map(([, pose]) => pose ?? 'idle')));
  assert.deepEqual(new Set(K.POSES), used);
  assert.equal(K.POSES[0], 'idle');
});

test('FV8: the site\'s own pictures are listed for the viewer, the crossbow\'s every metal among them, the studio left to its own listing', () => {
  const art = artListing();
  for (const metal of ['iron', 'steel', 'silver', 'elven', 'dwarven', 'mithril']) {
    for (const file of [`crossbow-${metal}.png`, `crossbow-${metal}-pair.png`, `crossbow-doll-${metal}.png`, `crossbow-icon-${metal}.png`]) {
      assert.ok(art.includes(`crossbow/${file}`), file);
    }
  }
  assert.ok(art.includes('pistolet-doll.png') && art.includes('thunderlock-frames.png'), 'the guns\' pictures');
  assert.ok(!art.some((path) => path.startsWith('studio/')), 'the studio keeps its own listing');
  const folders = K.studioFolders(art.map((path) => `@art/${path}`));
  assert.ok(folders['@art/crossbow'].pictures.length >= 30);
});

test('FV9: a choice sent in the address is read back whole, the horse\'s look with it, over the page\'s defaults', () => {
  const base = { tab: 'person', person: { mounted: false, horse: { coat: 0, pattern: 0, legs: 0, mount: 0, seed: 1 } }, zoom: 3 };
  for (const coat of [0, 1, 2, 3]) {
    const sent = { tab: 'person', person: { mounted: true, horse: { coat, pattern: 2, legs: 1, mount: coat, seed: 9 } }, playing: true };
    const hash = hashOfChoice(sent);
    assert.ok(!decodeURIComponent(hash).includes('playing'), 'playing is never sent');
    const got = choiceOfHash(hash, base);
    assert.deepEqual(got.person.horse, sent.person.horse, `coat ${coat}`);
    assert.equal(got.person.mounted, true);
    assert.equal(got.zoom, 3, 'what the address leaves out is the default');
  }
  assert.deepEqual(choiceOfHash('#%7Bbroken', base), base, 'an address that does not read is the default');
  assert.notEqual(choiceOfHash('', base), base, 'a copy, never the defaults themselves');
});
