// A world boss's plain blow on me, through my armour: what lands, and the screen's word for the health the armour saved.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { throughMyArmour } from '../../src/scenes/plainBlowOnMe.js';
import { breachBlow } from '../../src/combat/breachArmour.js';
import { mountHitNumbers, unmountHitNumbers } from '../../src/ui/hitNumbers.js';
import { playerBody, inSuit, DAEDRIC } from '../armouredBody.mjs';
import { hitNumberDocument } from '../hitNumberDocument.mjs';

/** The body's health, over the blow of 600 or under it. */
const withHealth = (health) => ({ ...playerBody(50), health, maxHealth: 1000 });

test('a plain blow lands less what my armour takes, and the screen says how much health that saved', () => {
  const dom = hitNumberDocument();
  try {
    mountHitNumbers();
    assert.equal(throughMyArmour(withHealth(1000), 600), 600);
    assert.equal(throughMyArmour(null, 600), 600, 'no body to read: whole');
    assert.deepEqual(dom.words(), [], 'nothing worn, nothing said');
    const suited = inSuit(withHealth(1000), DAEDRIC), landed = throughMyArmour(suited, 600);
    assert.equal(landed, breachBlow(suited, 600));
    assert.ok(landed < 600);
    assert.deepEqual(dom.words(), [['hitnum hitnum-armour', `Armor stopped ${600 - landed}`]]);
    throughMyArmour(inSuit(withHealth(landed), DAEDRIC), 600);
    assert.deepEqual(dom.words(), [['hitnum hitnum-armour', `Armor stopped ${600 - landed}`]], 'a blow that kills through the armour adds nothing');
  } finally {
    unmountHitNumbers();
    delete globalThis.document;
  }
});
