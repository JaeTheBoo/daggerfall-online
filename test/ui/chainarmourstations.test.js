// Mail at the anvil, and Brigandine and its two leathers at the loom, drawn into the stand-in document: listed in every
// metal while the switch lets this player make them, and gone while it does not or has not answered yet.
import test from 'node:test';
import assert from 'node:assert/strict';
import { hostStations, later, openPage, refinery } from '../craftStation.mjs';
import { installRoleplayRealismItems } from '../../src/systems/roleplayRealismItems/rriInstall.js';
import { TEMPER_HOW } from '../../src/ui/professions/profPages.js';

installRoleplayRealismItems({ fetchBytes: async () => new Uint8Array(0) });

const HOME = { kind: 'home', fee: 0 };
const MAIL = [
  'Mail Hauberk',
  'Mail Chausses',
  'Mail Coif',
  'Mail Left Spaulder',
  'Mail Right Spaulder',
  'Mail Gloves',
  'Mail Sollerets',
];
const BRIGANDINE = ['Jerkin', 'Cuisse', 'Helmet', 'Left Vambrace', 'Right Vambrace', 'Gloves', 'Boots'].map(
  (piece) => `Brigandine ${piece}`,
);
/** What the loom weaves and spins. */
const CLOTHS = ['cloth:silk', 'cloth:linen', 'cloth:wool'];
const GOODS = {
  'ingot:daedric': 9,
  'metal:brass': 2,
  'leather:dragonscale': 9,
  'leather:hardened': 4,
  'leather:reinforced': 3,
  'hide:spider': 2,
  'hide:dragonling': 1,
};

/** A station's page for a Master, on one family. @param {'forge'|'loom'} station @param {string} family @param {any} over */
function stand(station, family, over = {}) {
  const { calls } = hostStations({
    held: GOODS,
    ranks: { smithing: 100, outfitting: 100 },
    stations: { [station]: HOME },
    over,
  });
  const page = openPage();
  page.choice(family).onclick();
  const patterns = () => page.nodes('.prof-recipe').map((card) => card.querySelector('b').textContent);
  return { page, patterns, refining: refinery(page.root, station), calls };
}
const OPEN = { chainArmourOpen: () => true };

test('the anvil lists the seven mail pieces after the plate in ten metals, and makes the one that is picked', async () => {
  const { page, patterns, calls } = stand('forge', 'Armour', OPEN);
  assert.deepEqual(
    patterns().filter((name) => name.startsWith('Mail')),
    MAIL,
  );
  assert.ok(patterns().indexOf('Cuirass') < patterns().indexOf('Mail Hauberk'));
  page.pattern('Mail Hauberk').onclick();
  const metals = [...page.nodes('.prof-made')[0].querySelectorAll('button')].map((button) => button.textContent);
  assert.equal(metals.length, 10);
  assert.ok(
    metals.some((word) => word.startsWith('Iron')) && !metals.some((word) => word.startsWith('Warforged')),
    'no Warforged mail',
  );
  page.button('Quick craft').onclick();
  await later();
  assert.deepEqual(
    calls.map((call) => [call.kind, call.id]),
    [['craft', 'mail-hauberk:daedric']],
  );
  page.close();
});

test('the loom sews the two better leathers from what is held, and lists the seven Brigandine pieces with the leather armour', async () => {
  const { page, patterns, refining, calls } = stand('loom', 'Leather', OPEN);
  assert.deepEqual(
    patterns().filter((name) => name.startsWith('Brigandine')),
    BRIGANDINE,
  );
  assert.ok(patterns().includes('Cuirass'));
  page.pattern('Brigandine Jerkin').onclick();
  assert.match(page.text(), /leather:dragonscale/, 'the metal names its leather');
  refining.open();
  assert.deepEqual(
    refining.goods(),
    ['leather:cured', 'leather:hardened', 'leather:reinforced', 'leather:dragonscale', ...CLOTHS],
    'between the cures and the weaves',
  );
  refining.pick('leather:dragonscale');
  assert.match(refining.text(), /leather:dragonscale x3/);
  refining.pick('leather:reinforced');
  refining.button('Refine').onclick();
  await later();
  assert.deepEqual(
    calls.map((call) => [call.kind, call.id]),
    [['smelt', 'sew:reinforced']],
  );
  page.close();
});

test('while the switch is shut, or has not answered, neither station lists them; the rest of each stands, and the page asks once an answer comes', () => {
  for (const over of [{ chainArmourOpen: () => false }, {}]) {
    const anvil = stand('forge', 'Armour', over);
    assert.ok(anvil.patterns().includes('Cuirass') && !anvil.patterns().some((name) => name.startsWith('Mail')));
    anvil.page.close();
    const loom = stand('loom', 'Leather', over);
    assert.ok(loom.patterns().includes('Cuirass') && !loom.patterns().some((name) => name.startsWith('Brigandine')));
    loom.refining.open();
    assert.deepEqual(
      loom.refining.goods(),
      ['leather:cured', 'leather:hardened', ...CLOTHS],
      'the cures and the weaves stand',
    );
    loom.page.close();
  }
  /** @type {Array<() => void>} */
  const wakes = [];
  const waiting = stand('forge', 'Armour', {
    chainArmourOpen: (wake) => {
      wakes.push(wake);
      return false;
    },
  });
  assert.ok(wakes.length && wakes.every((wake) => typeof wake === 'function'), 'told how to wake the page');
  waiting.page.close();
});

test('the temper at the loom says it takes Brigandine', () => {
  assert.match(TEMPER_HOW('loom'), /leather armor, Brigandine or a garment/);
});
