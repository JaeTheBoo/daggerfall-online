// EVER-PORTAL - THE EVERLASTING PORTAL STONE: the Portal Stone's use, never spent. The laws pinned here:
//   - THE ROW: template 578, its own (no stack), bound (the realm's list names it), miscellany, lawful, known to a copy.
//   - THE USE: the pack's Use hands it to the same `openPortal` door as a Portal Stone's; the pick finds it there and
//     leaves it there. The Portal Book's spot opens with it before any Portal Stone, and its window says so.
//   - NO WAY TO GET IT YET: nothing in src/ calls its maker but its own home.

import '../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync, readdirSync, statSync } from 'node:fs';
import { join } from 'node:path';
import * as PS from '../../src/systems/portalStone.js';
import { EVER_PORTAL_STONE_TEMPLATE, everPortalStone, isEverPortalStone, isPortalStone, portalStones } from '../../src/systems/gate/gateSpoils.js';
import { BOUND_TEMPLATES } from '../../src/net/realm/realmTradeLaw.js';
import { isBound } from '../../src/systems/item/itemBound.js';
import { isStackable } from '../../src/systems/inventory.js';
import { itemFindings, templateGroups } from '../../src/systems/item/itemLaw.js';
import { templateByIndex } from '../../src/systems/item/itemTemplates.js';
import { useItem } from '../../src/systems/useItem.js';
import { survivalInfoTokens } from '../../src/systems/item/itemInfo.js';

test('EVER-PORTAL the row: 578, one a record, bound, miscellany, lawful', () => {
  const stone = everPortalStone();
  assert.equal(stone.templateIndex, EVER_PORTAL_STONE_TEMPLATE);
  assert.equal(EVER_PORTAL_STONE_TEMPLATE, 578);
  assert.equal(templateByIndex(578)?.name, 'Everlasting Portal Stone');
  assert.equal(stone.group, 'UselessItems2');
  assert.deepEqual(templateGroups(578), ['UselessItems2']);
  assert.equal(isEverPortalStone(stone), true);
  assert.equal(isPortalStone(stone), false, 'never counted as a spendable Portal Stone');
  assert.equal(PS.opensPortal(stone), true);
  assert.equal(PS.opensPortal(portalStones(1)), true);
  assert.equal(isStackable(stone), false);
  assert.equal(isBound(stone), true);
  assert.ok(BOUND_TEMPLATES.includes(578));
  assert.deepEqual(itemFindings(stone), [], 'the item law takes it');
});

test('EVER-PORTAL the use: the Portal Stone door; the pick never spends it', () => {
  const stone = everPortalStone();
  const r = useItem(stone, [stone], { entity: { items: [stone] } });
  assert.equal(r?.kind, 'openPortal');
  assert.equal(r?.item, stone);
  const pack = [stone];
  for (let i = 0; i < 5; i++) assert.equal(PS.spendPortalStone(stone, pack), true);
  assert.deepEqual(pack, [stone], 'still in the pack');
  assert.equal(PS.spendPortalStone(stone, []), false, 'a stone not there opens nothing');
});

test('EVER-PORTAL the card says it is never used up; the Portal Stone card does not', () => {
  const ever = survivalInfoTokens(everPortalStone()).map((r) => r.text);
  assert.equal(ever[0], 'Everlasting Portal Stone');
  assert.ok(ever.includes('It is never used up.'));
  assert.ok(!survivalInfoTokens(portalStones(1)).some((r) => r.text === 'It is never used up.'));
});

test('EVER-PORTAL the book opens a spot with it first', () => {
  const host = readFileSync(new URL('../../src/scenes/portalStoneHost.js', import.meta.url), 'utf8');
  assert.match(host, /items\.find\(isEverPortalStone\) \?\? items\.find\(\(i\) => isPortalStone\(i\) && !i\.locked\)/);
});

test('EVER-PORTAL nothing gives one yet: no file but its home calls its maker', () => {
  const root = new URL('../../src/', import.meta.url).pathname;
  const hits = [];
  const walk = (dir) => {
    for (const name of readdirSync(dir)) {
      const p = join(dir, name);
      if (statSync(p).isDirectory()) walk(p);
      else if (p.endsWith('.js') && /everPortalStone\(/.test(readFileSync(p, 'utf8'))) hits.push(p.slice(root.length));
    }
  };
  walk(root);
  assert.deepEqual(hits, [], 'only its own home names it, and nothing calls it');
});
