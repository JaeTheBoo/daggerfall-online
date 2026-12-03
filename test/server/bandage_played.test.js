// A realism bandage used, played through under `ownMode` `skills:server`: the page's own Use (the kit's UseBandage,
// rriKits.js) and its pack watch (systems/packWatch.js) over a real home. The bandage is told used up, the home
// lets it go and gives Medical, one of a stack and the last alike, and the page's own tally counts nothing. A bandage
// the home never held earns nothing.
import { modsOff } from '../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { setModSetting } from '../../src/systems/modSettings.js';
import { useBandage } from '../../src/systems/roleplayRealismItems/rriKits.js';
import { mintCondition, setItemFields } from '../../src/systems/item/itemTemplates.js';
import { BANDAGE_TEMPLATE } from '../../src/systems/roleplayRealismItems/rriRealism.js';
import { setPackHome, packRead } from '../../src/systems/packWatch.js';
import { setPracticeHome } from '../../src/systems/practiceDoor.js';
import { SKILLS } from '../../src/systems/skills.js';
import { holdAllSkills } from '../../src/net/realm/saveOwners.js';
import { standHome } from '../homeHarness.mjs';

const MED = SKILLS.Medical;
const bandage = (/** @type {object} */ more) => ({ ...mintCondition(setItemFields({ group: 'UselessItems2', templateIndex: BANDAGE_TEMPLATE })), ...more });
const told = (/** @type {any} */ X) => X.ws.all('own').reduce((n, /** @type {any} */ f) => n + (f.u?.[MED] ?? 0), 0);
const settle = async () => {
  for (let n = 0; n < 30; n++) await new Promise((r) => setImmediate(r));
};

test('a bandage used, played: the home lets each go and gives Medical once, one of a stack and the last of them (mutants: the page tells nothing; the last told by kind)', async (t) => {
  setModSetting('roleplay-realism-items', 'Enabled', true);
  setModSetting('roleplay-realism-items', 'bandaging', true);
  const H = await standHome('on', { items: [bandage({ stackCount: 2 })] });
  H.env.OWN_MODE = 'skills:server';
  t.after(() => {
    setPackHome(null);
    setPracticeHome(false);
    holdAllSkills(false);
    modsOff();
  });
  const save = JSON.parse(H.home.held.save);
  const entity = { items: structuredClone(save.items), wagonItems: [], bagItems: [], goldPieces: save.goldPieces, health: 10, maxHealth: 100, skills: new Array(35).fill(30), skillUses: new Array(35).fill(0), activeEffects: [] };
  let q = 0;
  const session = {
    pack: async (/** @type {any} */ asks) => {
      const n = ++q;
      await H.send({ t: 'pack', q: n, ...asks });
      const f = H.ws.frames.find((/** @type {any} */ g) => g.t === 'packed' && g.q === n);
      return f?.ok ? { ok: true, rs: f.rs ?? [], us: f.us ?? [], ws: f.ws ?? [] } : { ok: false, why: f?.why ?? 'timeout' };
    },
  };
  setPackHome(session, entity, { later: () => {} });
  setPracticeHome(true);
  // the home's answers say every slot is the server's (`ss`), as the page then holds it
  holdAllSkills(true);
  await packRead();
  // one of the stack, then the last of it, which the home holds by kind until its save says one
  const stack = entity.items[0];
  assert.equal(useBandage(stack, entity.items, { entity }).kind, 'bandaged');
  await settle();
  assert.equal(told(H), 1, 'one of a stack: one use');
  assert.equal(useBandage(stack, entity.items, { entity }).kind, 'bandaged');
  await settle();
  assert.deepEqual([entity.items.length, told(H)], [0, 2], 'the last of them: one more');
  assert.equal(entity.skillUses[MED], 0, 'and the page counted none of it');
  // a bandage the home never held earns nothing
  const stray = bandage({ stackCount: 2 });
  entity.items.push(stray);
  useBandage(stray, entity.items, { entity });
  await settle();
  assert.equal(told(H), 2);
});
