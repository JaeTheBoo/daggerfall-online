// A home's enchanting station offers both of its works when it is pressed: Daggerfall's item maker, and Disenchanting in
// the craft's own window. Every other station opens the one work it has. Driven through the host's own functions
// (worldModes.js useDecorStation, openStationMaker, offerStationActs).
import '../chargenDom.mjs';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { createRequire } from 'node:module';

import { ChoiceWindow } from '../../src/ui/talkWindow.js';
import { SERVICE_LABEL, SERVICE_DESTINATION, isServiceBox } from '../../src/systems/guild/guildServiceFlow.js';
import { DECOR_STATIONS, DECOR_STATION_SERVICES, DECOR_STATION_NAMES } from '../../src/net/decorLaw.js';
import {
  STORES_ACT_STATIONS, PROF_STATIONS, stationDoorAt, stationActLabel, ENCHANTING_HOW, ALCHEMY_HOW,
} from '../../src/ui/professions/profPages.js';

const require = createRequire(import.meta.url);
const { parse } = require('acorn');
const src = (p) => readFileSync(new URL(`../../${p}`, import.meta.url), 'utf8');

// ─── THE HOST'S PRESS, AS IT SHIPS ──────────────────────────────────

const M = src('src/scenes/worldModes.js');
const fns = {};
(function walk(n) {
  if (!n || typeof n !== 'object') return;
  if (n.type === 'FunctionDeclaration' && ['useDecorStation', 'openStationMaker', 'offerStationActs'].includes(n.id?.name)) fns[n.id.name] = M.slice(n.start, n.end);
  for (const v of Object.values(n)) if (Array.isArray(v)) v.forEach(walk); else if (v && typeof v === 'object') walk(v);
})(parse(M, { ecmaVersion: 'latest', sourceType: 'module' }));

test('STATION-DOOR: the host\'s three functions are found', () => {
  assert.deepEqual(Object.keys(fns).sort(), ['offerStationActs', 'openStationMaker', 'useDecorStation']);
});

/** The three functions over a stub room - `online` whether the crafts work (forgeOffered), `owner` whether the
 *  room is mine, `makerOpens` whether the maker's art has landed - the doors writing the host's own slot, as
 *  mountServiceWindow and openPauseFlow's show do. */
function rig(opts) {
  const log = { said: [], flows: [], pauses: [], focus: [] };
  let host = null;
  const env = {
    stationOwnerHere: () => opts?.owner ?? true, decorMayStation: () => false, decorStationShut: () => false, hallMemberHere: () => false, caravanGuestHere: () => false, interiorHome: (opts?.owner ?? true) ? null : { owner: 'Someone' },   // PIN MOVED (FB1018D HOME-BENCH): the press asks the stations' owner question; a visitor is not granted the station
    homeBelongsLine: () => 'This is not your home.', say: (t) => log.said.push(t),
    PROF_STATIONS, forgeOffered: () => opts?.online ?? true, stationColdLine: (k) => `cold ${k}`,
    interiorKeyCtx: { togglePause: (o) => { log.pauses.push({ ...o, slotWas: host.slot }); host.slot = { pause: true }; } },
    STORES_ACT_STATIONS, stationDoorAt: (k) => { log.focus.push(k); return stationDoorAt(k); },
    stationActLabel,   // PIN MOVED (AUDIT HORIZONTAL A7): the chooser's option is profPages.js's, in the player's language
    townTalk: null, DECOR_STATION_SERVICES, DECOR_STATION_NAMES, SERVICE_LABEL, SERVICE_DESTINATION, isServiceBox, ChoiceWindow,
    openServiceFlow: (dest) => { log.flows.push(dest); if (opts?.makerOpens ?? true) host.slot = { maker: dest }; return null; },
    DECOR_STATION_REFUSED: 'refused', DECOR_STATION_NOT_READY: 'not ready',
  };
  const body = `let interiorOverlay = null;\n${fns.useDecorStation}\n${fns.openStationMaker}\n${fns.offerStationActs}\n`
    + 'return { press: useDecorStation, get slot() { return interiorOverlay; }, set slot(v) { interiorOverlay = v; } };';
  host = Function(...Object.keys(env), body)(...Object.values(env));
  return { host, log };
}

test('STATION-DOOR: an enchanting station pressed online offers Daggerfall\'s item maker and Disenchanting - the press opens no maker by itself (mutants: the chooser never offered; offered offline)', () => {
  const { host, log } = rig();
  host.press({ station: 'enchant' });
  assert.equal(log.flows.length, 0, 'nothing opened under the chooser');
  const c = host.slot;
  assert.equal(c?.isChoiceWindow, true, 'the chooser stands in the room\'s slot');
  assert.deepEqual(c.lines, ['Enchanting station']);
  assert.deepEqual(c.options.map((o) => [o.code, o.label]), [['Digit1', '1 - Make Magic Items'], ['Digit2', '2 - Disenchant'], ['Escape', 'Esc - close']]);
  // offline (the crafts are not), the press is the maker's, as it always was
  const off = rig({ online: false });
  off.host.press({ station: 'enchant' });
  assert.deepEqual(off.log.flows, ['guildServiceItemMaker']);
  assert.deepEqual(off.host.slot, { maker: 'guildServiceItemMaker' });
});

test('STATION-DOOR: "2 - Disenchant" empties the slot, hands the door its station and opens its craft; "1" opens the item maker; Esc nothing (mutants: the slot left full under the door; the focus never handed; the wrong page)', () => {
  let { host, log } = rig();
  host.press({ station: 'enchant' });
  const c = host.slot;
  c.input('Digit2');
  assert.equal(c.done, true);
  assert.deepEqual(log.focus, ['enchant']);
  assert.equal(log.pauses.length, 1);
  assert.equal(log.pauses[0].at, 'craft:enchant');
  assert.equal(log.pauses[0].slotWas, null, 'THE SLOT IS EMPTIED BEFORE THE OCCUPANT IS TOLD - the pause opens on a free slot');
  assert.deepEqual(host.slot, { pause: true });
  assert.equal(log.flows.length, 0, 'no maker under the page');

  ({ host, log } = rig());
  host.press({ station: 'enchant' });
  host.slot.input('Digit1');
  assert.deepEqual(log.flows, ['guildServiceItemMaker']);
  assert.deepEqual(host.slot, { maker: 'guildServiceItemMaker' });
  assert.deepEqual([log.pauses.length, log.focus.length, log.said.length], [0, 0, 0]);

  ({ host, log } = rig());
  host.press({ station: 'enchant' });
  const esc = host.slot;
  esc.input('Escape');
  assert.equal(esc.done, true);
  assert.deepEqual([log.flows.length, log.pauses.length, log.focus.length], [0, 0, 0]);
});

test('STATION-DOOR: the maker\'s "not ready" is said when the chooser\'s maker could not open - the slot read empty, not the chooser (mutant: the chooser left in the slot)', () => {
  const { host, log } = rig({ makerOpens: false });
  host.press({ station: 'enchant' });
  host.slot.input('Digit1');
  assert.deepEqual(log.said, ['not ready']);
  assert.equal(host.slot, null);
});

test('STATION-DOOR: the alchemy station opens its potion maker at once - online the Potion Maker, which mixes; the spellmaking station and the crafts\' own stations open their craft; a visitor is still told whose home it is (mutants: the table widened or narrowed)', () => {
  let { host, log } = rig();
  host.press({ station: 'alchemy' });
  assert.deepEqual([log.flows, host.slot, log.pauses], [['guildServicePotionMaker'], { maker: 'guildServicePotionMaker' }, []], 'no chooser: the maker is the act');

  ({ host, log } = rig());
  host.press({ station: 'spells' });
  assert.deepEqual(log.flows, ['guildServiceSpellMaker'], 'the spell maker has no craft - straight to it');

  ({ host, log } = rig());
  host.press({ station: 'forge' });
  assert.deepEqual([log.flows.length, log.pauses.map((p) => p.at), log.focus], [0, ['craft:anvil'], ['forge']], 'a forge opens its craft, no chooser');

  ({ host, log } = rig({ owner: false }));
  host.press({ station: 'enchant' });
  assert.deepEqual([log.said, host.slot], [['This is not your home.'], null]);
});

test('STATION-DOOR: the table is the stations with a Daggerfall maker AND an act on the Stores page - every one a station, none the page\'s own; each maker\'s label is Daggerfall\'s service label', () => {
  assert.deepEqual(STORES_ACT_STATIONS, { enchant: 'Disenchant' });
  for (const k of Object.keys(STORES_ACT_STATIONS)) {
    assert.ok(DECOR_STATIONS.includes(k), k);
    assert.ok(!PROF_STATIONS.includes(k), k);
    assert.ok(DECOR_STATION_SERVICES[k], `${k} has a maker`);
  }
  assert.equal(Object.isFrozen(STORES_ACT_STATIONS), true);
});

test('STATION-DOOR: each craft\'s own page says where its act is done', () => {
  assert.match(ENCHANTING_HOW(0), /^Enchanting rises as you break crafted pieces into Arcane Essence at an enchanting station\. Mages Guild halls and your home have one\./);
  assert.match(ALCHEMY_HOW, /^Mix potions in the Potion Maker at an alchemy station: Alchemists, Mages Guild halls and your home have one\. With a Mortar and Pestle in your pack, you can open it anywhere/);
});
