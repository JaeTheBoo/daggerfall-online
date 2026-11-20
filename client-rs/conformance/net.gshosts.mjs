// The game server's feature hosts, recorded off the real JS: each createGs*Host (src/scenes/gs*Host.js) driven with a
// fake socket, clock, entity and world over scripted server frames. Each step records what the host sent, what it
// told the game (the fakes' calls) and the state it shows. The routing between them is gsShadowHost.js's, recorded
// by net.gs.mjs; here each host stands alone. Writes fixtures/net/gshosts.json. Imported by net.fixture.mjs.
import { writeFileSync, mkdirSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { dirname, join } from 'node:path';

const here = dirname(fileURLToPath(import.meta.url));
const OUT = join(here, 'fixtures', 'net');
mkdirSync(OUT, { recursive: true });

const gsWire = await import('../../src/net/gsWire.js');
const { createGsVitalsHost, doorClaims } = await import('../../src/scenes/gsVitalsHost.js');
const { createGsFoesHost, gsHitOf, gsAllyOf, layoutBlow, encounterBlow, allyBlow, corpseSpell } = await import('../../src/scenes/gsFoesHost.js');
const { createGsLootHost } = await import('../../src/scenes/gsLootHost.js');
const { createGsWearHost, WEAR_LOOK_MS } = await import('../../src/scenes/gsWearHost.js');
const { createGsMagicHost, SERVED_COSTS_KEPT } = await import('../../src/scenes/gsMagicHost.js');
const { createGsLedHost, ledKind, ledMarks, LED_REPORT_MS, LED_ASK_AGAIN_MS, LED_ASK_LOST_MS } = await import('../../src/scenes/gsLedHost.js');
const { ledDoorOf, setLedHost, ledNumberOf } = await import('../../src/systems/ledDoor.js');
const { servedCasts } = await import('../../src/systems/servedCasts.js');
const { setPlayerDoor } = await import('../../src/systems/playerDoor.js');
const { midScreenText } = await import('../../src/ui/midScreenText.js');
const { itemUsed } = await import('../../src/net/gsItemUses.js');
const { placeUsed } = await import('../../src/net/gsPlaceUses.js');
const { maxFatigue } = await import('../../src/systems/statMods.js');
const { unequipSlot } = await import('../../src/systems/equip.js');
const { wornOf, unnamedSlots } = await import('../../src/systems/wearLaw.js');
const { ledGrant } = await import('../../src/net/standGrant.js');
const { eventAsk, eventTagOf } = await import('../../src/scenes/gsEventTag.js');
const { revenantAsk, namedRevenant, standTerms } = await import('../../src/systems/revenant/revenantSheet.js');
const { isAlly } = await import('../../src/scenes/gsAllies.js');
const { createEquipTable } = await import('../../src/characters/equipTable.js');

const flush = () => new Promise((r) => setImmediate(r));
const clone = (v) => (v === undefined ? null : JSON.parse(JSON.stringify(v)));

/** A socket that takes frames while open. */
function fakeSocket() {
  const s = { open: true, sent: [] };
  s.send = (f) => {
    if (!s.open) return false;
    s.sent.push(JSON.stringify(f));
    return true;
  };
  return s;
}

/** Fake timers on the fixture's clock: fired by a `tick` step. */
function fakeTimers(clock) {
  const list = new Map();
  let id = 0;
  return {
    setTimeout: (fn, ms) => { list.set(++id, { fn, at: clock() + ms }); return id; },
    clearTimeout: (i) => list.delete(i),
    due() { for (const [i, t] of [...list]) if (t.at <= clock()) { list.delete(i); t.fn(); } },
    next: () => (list.size ? Math.min(...[...list.values()].map((t) => t.at)) : null),
  };
}

// ---------------------------------------------------------------- vitals

async function vitalsRun(name, steps) {
  let clock = 0;
  const sock = fakeSocket();
  const timers = fakeTimers(() => clock);
  const modes = { mode: 'dungeon' };
  let live = true;
  let cv = 0;
  const entity = { health: 100, maxHealth: 120, magicka: 50, maxMagicka: 80, fatigue: 300.7, stats: { strength: 50, endurance: 40 } };
  const host = createGsVitalsHost(modes, { live: () => live, send: sock.send, entity, now: () => clock, timers, castSeen: () => cv });
  const pools = () => ({ h: entity.health, hm: entity.maxHealth, m: entity.magicka ?? null, mm: entity.maxMagicka ?? null, f: entity.fatigue, fm: maxFatigue(entity) });
  const records = [];
  for (const step of steps) {
    clock = step.at;
    sock.sent.length = 0;
    const events = [];
    const before = pools();
    switch (step.op) {
      case 'welcome': host.welcome(step.counted); break;
      case 'live': live = step.live; break;
      case 'mode': modes.mode = step.mode; break;
      case 'set': Object.assign(entity, step.set); break;
      case 'cv': cv = step.cv; break;
      case 'pump': events.push(host.pump(clock)); break;
      case 'tick': timers.due(); break;
      case 'harm': events.push(host.saw(step.frame, () => true)); break;
      case 'vit': events.push(host.apply(step.frame)); break;
      case 'item': itemUsed({ templateIndex: step.template }); break;
      case 'place': placeUsed(step.code); break;
      case 'sock': sock.open = step.open; break;
      case 'stop': host.stop(); break;
      default: throw new Error(`vitals: ${step.op}`);
    }
    await flush();
    records.push({ step, before, sent: [...sock.sent], events, state: { on: host.on, timerAt: timers.next(), pools: pools() } });
  }
  return { name, records };
}

const vitals = {
  claims: [
    [3, { evade: 'sigilSets', kept: [['lootPowers', 5]] }],
    [3, { evade: 'nobody', kept: [] }],
    [4, { kept: [['lootPowers', 2.345], ['nope', 9], ['firmament', 0.001]], shield: 1.005, save: 'arcanePowers', mercy: true }],
    [5, { kept: [], shield: 0, mercy: true }],
    [6, { kept: [['martialPowers', 7]], save: 'other', mercy: true }],
  ].map(([w, seen]) => ({ w, seen, claims: doorClaims(w, seen) })),
  scenarios: [
    await vitalsRun('reports paced, a word applied, uses declared, a fall and a rise, a failed send, a death', [
      { at: 0, op: 'pump' },
      { at: 10, op: 'welcome', counted: true },
      { at: 20, op: 'pump' },
      { at: 30, op: 'pump' },
      { at: 40, op: 'set', set: { health: 90 } },
      { at: 50, op: 'pump' },
      { at: 100, op: 'pump' },
      { at: 260, op: 'pump' },
      { at: 270, op: 'tick' },
      { at: 290, op: 'tick' },
      { at: 300, op: 'harm', frame: { t: 'harm', i: 1, dmg: 5, w: 7, ev: 99 } },
      { at: 301, op: 'pump' },
      { at: 600, op: 'pump' },
      { at: 610, op: 'item', template: 1703 },
      { at: 611, op: 'item', template: 7 },
      { at: 612, op: 'place', code: 2 },
      { at: 613, op: 'cv', cv: 4 },
      { at: 900, op: 'sock', open: false },
      { at: 901, op: 'pump' },
      { at: 902, op: 'sock', open: true },
      { at: 1200, op: 'pump' },
      { at: 1300, op: 'vit', frame: { t: 'vit', w: 9, c: 25 } },
      { at: 1301, op: 'vit', frame: { t: 'vit', w: 10, c: 0 } },
      { at: 1302, op: 'vit', frame: { t: 'vit', w: 10, cm: 70, cf: 10 } },
      { at: 1303, op: 'vit', frame: { t: 'vit', w: 11, c: 500 } },
      { at: 1600, op: 'pump' },
      { at: 1700, op: 'set', set: { health: 0 } },
      { at: 2000, op: 'pump' },
      { at: 2100, op: 'set', set: { health: 40 } },
      { at: 2110, op: 'pump' },
      { at: 2200, op: 'pump' },
      { at: 2500, op: 'set', set: { magicka: 49 } },
      { at: 2501, op: 'pump' },
      { at: 7200, op: 'set', set: { magicka: 48 } },
      { at: 7201, op: 'pump' },
      { at: 7300, op: 'vit', frame: { t: 'vit', w: 12, d: 1 } },
      { at: 7301, op: 'vit', frame: { t: 'vit', w: 13, d: 1 } },
      { at: 7400, op: 'stop' },
      { at: 7401, op: 'set', set: { health: 30 } },
      { at: 7402, op: 'pump' },
    ]),
    await vitalsRun('not counted, not live, a mode change, a held report stopped', [
      { at: 0, op: 'welcome', counted: false },
      { at: 10, op: 'pump' },
      { at: 20, op: 'vit', frame: { t: 'vit', w: 1, c: 5 } },
      { at: 30, op: 'welcome', counted: true },
      { at: 40, op: 'live', live: false },
      { at: 50, op: 'pump' },
      { at: 60, op: 'live', live: true },
      { at: 70, op: 'mode', mode: 'exterior' },
      { at: 80, op: 'pump' },
      { at: 90, op: 'set', set: { fatigue: 12, magicka: undefined } },
      { at: 100, op: 'pump' },
      { at: 110, op: 'stop' },
      { at: 400, op: 'tick' },
      { at: 410, op: 'mode', mode: 'menu' },
      { at: 420, op: 'welcome', counted: true },
      { at: 430, op: 'pump' },
    ]),
  ],
};

// ---------------------------------------------------------------- foes

async function foesRun(name, steps) {
  const sock = fakeSocket();
  const calls = [];
  const companion = { _ownSeq: 4, companion: 1, mobileType: 260, ai: { feet: [1.234, 2.5, -3.456] } };
  const modes = {
    mode: 'dungeon',
    dungeonCtx: { foes: [0, 1, 2].map(() => ({ entity: { unquiet: true } })).concat([companion]), _layoutFoes: 2, servedFoeBlow: (harm) => (calls.push(['servedFoeBlow', harm.i]), true) },
    setDungeonAuthority: (on) => calls.push(['authority', on]),
    applyDungeonFoes: (id, data) => (calls.push(['applyDungeonFoes', id, clone(data)]), true),
  };
  const host = createGsFoesHost(() => null, modes, { send: sock.send, log: () => {} });
  const relay = { sendHit: (d) => (calls.push(['relayHit', d]), 'relay'), sendAct: (d) => (calls.push(['relayAct', d]), 'relay') };
  host.route(relay);
  const records = [];
  for (const step of steps) {
    sock.sent.length = 0;
    calls.length = 0;
    let out = null;
    switch (step.op) {
      case 'welcome': host.welcome(step.on); break;
      case 'mode': modes.mode = step.mode; break;
      case 'apply': out = host.apply(step.data); break;
      case 'calm': out = [host.calm(step.frame), !!gsWire.readGsCalm(step.frame)]; break;
      case 'harm': out = host.harm(step.frame, () => null); break;
      case 'blow': out = !!readBlow(step.frame) && host.live && modes.mode === 'dungeon'; break;
      case 'hit': out = relay.sendHit(step.data); break;
      case 'act': out = relay.sendAct(step.data); break;
      case 'dead': companion.dead = step.dead; break;
      case 'stop': host.stop(); break;
      default: throw new Error(`foes: ${step.op}`);
    }
    for (const c of calls) if (c[0] === 'relayHit' || c[0] === 'relayAct') c[1] = clone(c[1]);
    records.push({ step, out, sent: [...sock.sent], calls: clone(calls), state: { live: host.live, unquiet: modes.dungeonCtx.foes.slice(0, 3).map((f) => f.entity.unquiet) } });
  }
  return { name, records };
}
const readBlow = (f) => gsWire.readGsBlow(f);

const BLOWS = [
  { i: 3 }, { i: 3, kind: 'arrow', dmg: 12.5 }, { i: 3, kind: 'spell', dmg: 99999 }, { i: 3, kind: 'kick' }, { i: 2, xs: 1, kind: 'arrow', dmg: -1 },
  { i: 0, xs: 1 }, { i: 1.5 }, { i: 2, own: 1 }, { i: 2, al: 1, ac: 4 }, { i: 2, al: 1, ac: 4, xs: 1 }, { i: 2, al: 1 }, { i: 2, cs: 1 },
  { i: -1 }, { i: 2, nv: 1 }, { i: 2, xs: 2 }, { i: 1, xs: 1, cs: 1 }, null, 'blow',
];
const foes = {
  blows: BLOWS.map((b) => ({
    b,
    layout: layoutBlow(b),
    encounter: encounterBlow(b),
    ally: allyBlow(b),
    corpse: corpseSpell(b),
    hit: b && typeof b === 'object' && Number.isInteger(b.i) ? gsHitOf(b) : null,
    allyOf: b && typeof b === 'object' ? gsAllyOf(b, { mobileType: 260, ai: { feet: [1.005, 0, -2.4449] } }) : null,
  })),
  scenarios: [
    await foesRun('a served dungeon: the stream stood, verdicts heard, blows and rests routed, then stopped', [
      { op: 'hit', data: { i: 3 } },
      { op: 'welcome', on: true },
      { op: 'apply', data: { k: 'dungeon:m1', lc: 3, f: [{ i: 0 }, { i: 1 }, { i: 2 }, { i: 1.5 }, { i: -1 }] } },
      { op: 'apply', data: { k: 'dungeon:m1', f: [{ i: 1 }] } },
      { op: 'apply', data: null },
      { op: 'calm', frame: { t: 'calm', i: 2, m: 7, s: 30 } },
      { op: 'calm', frame: { t: 'calm', i: 2, m: 7, s: 99 } },
      { op: 'harm', frame: { t: 'harm', i: 2, dmg: 5, mh: [3], bp: 2 } },
      { op: 'harm', frame: { t: 'harm', i: 2, dmg: -5 } },
      { op: 'blow', frame: { t: 'blow', i: 2, d: 4, q: 3 } },
      ...BLOWS.filter((b) => b && typeof b === 'object').map((b) => ({ op: 'hit', data: b })),
      { op: 'dead', dead: true },
      { op: 'hit', data: { i: 2, al: 1, ac: 4 } },
      { op: 'hit', data: { i: 2, al: 1, ac: 9 } },
      { op: 'act', data: { rs: { b: 1 } } },
      { op: 'act', data: { a: [1] } },
      { op: 'mode', mode: 'interior' },
      { op: 'hit', data: { i: 3 } },
      { op: 'act', data: { rs: { b: 1 } } },
      { op: 'calm', frame: { t: 'calm', i: 2, m: 7, s: 30 } },
      { op: 'mode', mode: 'dungeon' },
      { op: 'stop' },
      { op: 'hit', data: { i: 3 } },
      { op: 'apply', data: { k: 'dungeon:m1', f: [] } },
    ]),
    await foesRun('a welcome that runs no foes', [
      { op: 'welcome', on: 'yes' },
      { op: 'apply', data: { lc: 1 } },
      { op: 'hit', data: { i: 0 } },
    ]),
  ],
};

// ---------------------------------------------------------------- loot

async function lootRun(name, steps) {
  const sock = fakeSocket();
  const calls = [];
  const modes = { applyDungeonActions: (id, data) => (calls.push([id, clone(data)]), true) };
  const host = createGsLootHost(modes, { send: sock.send, log: () => {} });
  const records = [];
  for (const step of steps) {
    calls.length = 0;
    let out = null;
    switch (step.op) {
      case 'welcome': host.welcome(step.key, step.lb); break;
      case 'apply': out = host.apply(step.frame); break;
      case 'askWent': host.lane?.askWent(step.canon, step.g, step.at); break;
      case 'stop': host.stop(); break;
      default: throw new Error(`loot: ${step.op}`);
    }
    const lane = host.lane;
    const due = lane ? (step.due ?? []).map(([c, g, at]) => lane.askDue(c, g, at)) : [];
    const state = lane ? {
      key: lane.key, served: lane.served, bonus: [...lane.bonus], uids: [...lane.uids], whys: [...lane.whys], fresh: [...lane.fresh],
      bases: [...lane.bases], asked: [...lane.asked], due, refused: (step.refused ?? []).map((id) => lane.refusedText(id)),
    } : null;
    records.push({ step, out, calls: clone(calls), state: clone(state) });
  }
  return { name, records };
}
// pieces the item law keeps as they are, so a list read is the list sent
const PIECE = { templateIndex: 0, group: 'Gems', stackCount: 3, value: 250 };
const PIECE2 = { templateIndex: 0, group: 'Gems', value: 250 };
const { validLootList } = await import('../../src/systems/loot/loot.js');
for (const p of [PIECE, PIECE2]) if (JSON.stringify(validLootList([p])) !== JSON.stringify([p])) throw new Error('loot: the item law changed the fixture piece');
const UID = (n) => n.toString(16).padStart(16, '0');
const loot = {
  scenarios: [
    await lootRun('a judged dungeon: words, ids, refusals, lists and bonus kept, asks paced', [
      { op: 'apply', frame: { t: 'loot', l: [{ k: 'loot:1' }] } },
      { op: 'welcome', key: 'dungeon:m9', lb: true },
      { op: 'apply', frame: { t: 'loot', l: [{ k: 'loot:1', g: 1 }, { k: 'loot:01' }, { k: 'chest:1' }, 5, { k: 'enc:99999' }, { k: 'enc:100000' }], u: [['claim-a', UID(10)], ['claim-b', 'zz'], ['x', UID(3)], 'no'], n: [['claim-c', 'far'], ['claim-d', 'Far'], ['claim-e', 'wall']] }, refused: ['claim-c', 'claim-e', 'claim-a'] },
      { op: 'apply', frame: { t: 'loot', l: [], b: [['corpse:2', 3, [PIECE]], ['corpse:3', -1, []], ['corpse:4', 1, [PIECE], 'sig1'], ['corpse:5', 1, [PIECE], 'BAD'], ['corpse:6', 2, [PIECE, 'x']]], s: [['loot:7', 2, [PIECE, PIECE2], 'abc'], ['loot:8', 2, [PIECE]], ['loot:9', 1, [], 'h9']] } },
      { op: 'apply', frame: { t: 'loot', l: [], s: [['loot:7', 2, [PIECE2], 'abd'], ['loot:9', 2, [PIECE2], 'h9b']], b: [['corpse:2', 4, []]] } },
      { op: 'apply', frame: { t: 'loot', l: 'x' } },
      { op: 'apply', frame: { t: 'loot', l: [], b: Array.from({ length: 65 }, () => ['corpse:1', 1, []]) } },
      { op: 'askWent', canon: 'loot:7', g: 2, at: 1000, due: [['loot:7', 2, 2000], ['loot:7', 2, 3000], ['loot:7', 3, 1000], ['loot:8', 1, 0]] },
      { op: 'askWent', canon: 'loot:7', g: 2, at: 3000, due: [['loot:7', 2, 4999], ['loot:7', 2, 5000]] },
      ...Array.from({ length: 7 }, (_, i) => ({ op: 'askWent', canon: 'loot:7', g: 2, at: 10000 * (i + 1), due: [['loot:7', 2, 10000 * (i + 1) + 5000]] })),
      { op: 'apply', frame: { t: 'loot', l: [], u: Array.from({ length: 64 }, (_, i) => [`claim-${i}`, UID(i)]) } },
      { op: 'apply', frame: { t: 'loot', l: [], u: Array.from({ length: 64 }, (_, i) => [`claim-${i + 60}`, UID(i)]) } },
      { op: 'apply', frame: { t: 'loot', l: [], u: Array.from({ length: 64 }, (_, i) => [`claim-${i + 120}`, UID(i)]) } },
      { op: 'apply', frame: { t: 'loot', l: [], u: Array.from({ length: 64 }, (_, i) => [`claim-${i + 180}`, UID(i)]) } },
      { op: 'apply', frame: { t: 'loot', l: [], u: Array.from({ length: 64 }, (_, i) => [`claim-${i + 240}`, UID(i)]) } },
      { op: 'welcome', key: '', lb: 1 },
      { op: 'welcome', key: 'dungeon:m10', lb: 1 },
      { op: 'stop' },
      { op: 'apply', frame: { t: 'loot', l: [{ k: 'loot:1' }] } },
    ]),
  ],
};

// ---------------------------------------------------------------- wear

async function wearRun(name, steps) {
  let clock = 0;
  const sock = fakeSocket();
  const said = [];
  const a1 = { uid: UID(0xa1), templateIndex: 102, group: 'Armor', equipSlot: 0 };
  const b2 = { uid: UID(0xb2), templateIndex: 103, group: 'Armor', equipSlot: 1 };
  const loose = { templateIndex: 5, group: 'Armor', equipSlot: 3 };
  const equip = createEquipTable();
  equip.slots[0] = a1;
  equip.slots[1] = b2;
  equip.slots[3] = loose;
  const entity = { equip, items: [a1, b2, loose] };
  const peers = new Map([['peer-aa-1', { look: { items: [] } }]]);
  const host = createGsWearHost({ send: sock.send, entity, session: () => ({ peers }), now: () => clock, say: (t) => said.push(t) });
  const records = [];
  for (const step of steps) {
    clock = step.at;
    sock.sent.length = 0;
    said.length = 0;
    switch (step.op) {
      case 'welcome': host.welcome(); break;
      case 'pump': host.pump(); break;
      case 'unequip': unequipSlot(entity, step.slot); break;
      case 'worn': host.worn(step.frame); break;
      case 'kit': host.kit(step.frame); break;
      case 'sock': sock.open = step.open; break;
      case 'stop': host.stop(); break;
      default: throw new Error(`wear: ${step.op}`);
    }
    records.push({ step, sent: [...sock.sent], said: [...said], state: { worn: wornOf(entity), keep: unnamedSlots(entity), peer: clone(peers.get('peer-aa-1').look.items) } });
  }
  return { name, records };
}
const ROW = { templateIndex: 3, group: 'Armor', equipSlot: 2, material: 1 };
const wear = {
  scenarios: [
    await wearRun('sets told on change and on a look, a refusal laid back, kits kept', [
      { at: 0, op: 'pump' },
      { at: 10, op: 'welcome' },
      { at: 20, op: 'pump' },
      { at: 100, op: 'pump' },
      { at: 600, op: 'pump' },
      { at: 700, op: 'unequip', slot: 1 },
      { at: 710, op: 'sock', open: false },
      { at: 720, op: 'pump' },
      { at: 730, op: 'sock', open: true },
      { at: 740, op: 'pump' },
      { at: 1300, op: 'pump' },
      { at: 1400, op: 'worn', frame: { t: 'worn', q: 2, ok: 1 } },
      { at: 1410, op: 'worn', frame: { t: 'worn', q: 1, ok: 0, why: 0, worn: [] } },
      { at: 1420, op: 'worn', frame: { t: 'worn', q: 2, ok: 0, why: 9, worn: [] } },
      { at: 1430, op: 'worn', frame: { t: 'worn', q: 2, ok: 0, why: 2, worn: [[UID(0xa1), 0], [UID(0xb2), 1]] } },
      { at: 1440, op: 'pump' },
      { at: 2000, op: 'pump' },
      { at: 2100, op: 'kit', frame: { t: 'kit', k: [['peer-aa-1', [ROW]], ['peer-bb-2', []]] } },
      { at: 2110, op: 'pump' },
      { at: 2120, op: 'kit', frame: { t: 'kit', k: [['peer-aa-1', null], ['x', []]] } },
      { at: 2130, op: 'kit', frame: { t: 'kit', k: [['peer-bb-2', null], ['peer-aa-1', [ROW, ROW]]] } },
      { at: 2140, op: 'stop' },
      { at: 3000, op: 'unequip', slot: 0 },
      { at: 3010, op: 'pump' },
      { at: 3020, op: 'welcome' },
      { at: 3030, op: 'pump' },
    ]),
  ],
};

// ---------------------------------------------------------------- magic

const STOCK = { index: 5, rangeType: 2, element: 0, effects: [{ type: 1, subType: 0 }] };
const MADE = { custom: true, rangeType: 0, element: 1, effects: [{ type: 3, subType: 0, durationBase: 1, durationMod: 0, durationPerLevel: 1, chanceBase: 0, chanceMod: 0, chancePerLevel: 0, magnitudeBaseLow: 2, magnitudeBaseHigh: 4, magnitudeLevelBase: 1, magnitudeLevelHigh: 1, magnitudePerLevel: 1 }, { type: -1 }] };
const TOUCH = { index: 7, rangeType: 1, element: 2, effects: [{ type: 2 }] };
const BAD = { custom: true, rangeType: 9, element: 1, effects: [] };
const LOOSE = { index: 9, rangeType: 4, element: 3, effects: [{ type: 4 }] };
const BOOK = [STOCK, MADE, TOUCH, BAD, { ...LOOSE }];

async function magicRun(name, steps) {
  const sock = fakeSocket();
  const calls = [];
  const modes = { mode: 'dungeon' };
  let live = true;
  const wand = { uid: UID(0xc3), templateIndex: 9 };
  const rod = { templateIndex: 10 };
  const entity = { spells: BOOK, items: [rod, wand], health: 50, magicka: 40, maxMagicka: 60, activeEffects: [] };
  setLedHost({ doorOf: () => ({ held: (f) => f?.held === true }) });
  setPlayerDoor({ servedRound: (r) => calls.push(['round', clone(r)]), restore: (h, f, m) => calls.push(['restore', h, f, m]) });
  const host = createGsMagicHost(modes, { live: () => live, send: sock.send, entity, frameOf: () => (modes.mode === 'exterior' ? { to: (p) => [p[0] / 2, p[1], p[2] / 2] } : modes.mode === 'interior' ? { at: [10, 0, 10] } : null) });
  const door = servedCasts();
  const tokens = new Map();
  const tokenOf = (t) => (t == null ? null : tokens.get(t) ?? tokens.set(t, { cost: t === 'free' ? undefined : 7, id: t }).get(t));
  const records = [];
  for (const step of steps) {
    sock.sent.length = 0;
    calls.length = 0;
    midScreenText.text = '';
    let out = null;
    const sp = step.spell == null ? null : BOOK[step.spell];
    switch (step.op) {
      case 'live': live = step.live; break;
      case 'mode': modes.mode = step.mode; break;
      case 'set': Object.assign(entity, step.set); break;
      case 'cast': out = door.cast(sp, step.eye, step.dir, !!step.free, !!step.elsewhere, tokenOf(step.token), step.item == null ? null : entity.items[step.item]); break;
      case 'gift': out = door.gift(tokenOf(step.token), step.ids); break;
      case 'land': out = door.land(sp, step.foe, tokenOf(step.token)); break;
      case 'raise': out = door.raise(sp, step.eye, step.dir); break;
      case 'ally': out = door.ally(sp, step.eye, step.dir, step.id); break;
      case 'holds': out = door.holds(step.foe, (f) => f.puppet === true, sp); break;
      case 'verdict': out = host.verdict(step.frame); break;
      case 'gain': out = host.gain(step.frame) ?? null; break;
      case 'rounds': out = host.rounds(step.frame); break;
      case 'landing': {
        const l = host.landing(gsWire.readGsHarm(step.frame));
        out = l === undefined ? 'undefined' : l === null ? 'null' : 'function';
        break;
      }
      case 'welcome': host.welcome(); break;
      default: throw new Error(`magic: ${step.op}`);
    }
    await flush();
    const said = midScreenText.text || null;
    records.push({ step, out, sent: [...sock.sent], calls: clone(calls), said, state: { seen: host.seen, magicka: entity.magicka, tokens: clone([...tokens.values()]) } });
  }
  setLedHost(null);
  setPlayerDoor(null);
  return { name, records };
}
const { allyCastable } = await import('../../src/systems/allyCast.js');
const magic = {
  book: BOOK,
  gift: BOOK.map((sp) => allyCastable(sp)),
  items: [{ uid: null, place: 0 }, { uid: UID(0xc3), place: 1 }],
  scenarios: [
    await magicRun('casts up in a dungeon and a building, verdicts set the magicka right, gifts, lands, raises, allies', [
      { op: 'cast', spell: 0, eye: [1.234, 2.5, 3.3333], dir: [0.123456, 0, 0.99], token: 't1' },
      { op: 'cast', spell: 1, eye: [0, 0, 0], dir: [0, 0, 1], token: 't2', elsewhere: true },
      { op: 'cast', spell: 3, eye: [0, 0, 0], dir: [0, 0, 1] },
      { op: 'cast', spell: 0, eye: [0, 0, 0], dir: [0, 0, 1], free: true, item: 1, token: 'free' },
      { op: 'cast', spell: 0, eye: [0, 0, 0], dir: [0, 0, 1], free: true, item: 0, token: 'f2' },
      { op: 'cast', spell: 1, eye: [0, 0, 0], dir: [0, 0, 1], free: true, item: 0 },
      { op: 'verdict', frame: { t: 'spell', n: 1, c: 10 } },
      { op: 'verdict', frame: { t: 'spell', n: 2, c: 7 } },
      { op: 'verdict', frame: { t: 'spell', n: 3, c: 0, no: 1 } },
      { op: 'verdict', frame: { t: 'spell', n: 99, c: 5 } },
      { op: 'verdict', frame: { t: 'spell', n: 4, c: -1 } },
      { op: 'set', set: { magicka: 59 } },
      { op: 'cast', spell: 0, eye: [0, 0, 0], dir: [0, 0, 1], token: 't3' },
      { op: 'verdict', frame: { t: 'spell', n: 6, c: 0, no: 1 } },
      { op: 'gift', token: 't1', ids: Array.from({ length: 17 }, (_, i) => `mate-${i}-xx`) },
      { op: 'gift', token: 'nope', ids: ['mate-1-xx'] },
      { op: 'holds', foe: { puppet: true }, spell: 0 },
      { op: 'holds', foe: { puppet: true, _ownFrom: 'x' }, spell: 2 },
      { op: 'holds', foe: { held: true }, spell: 2 },
      { op: 'holds', foe: { held: true, companion: 1 }, spell: 2 },
      { op: 'raise', spell: 1, eye: [1.111, 0, 0], dir: [0.333333, 0, 0] },
      { op: 'ally', spell: 2, eye: [1, 1, 1], dir: [0, 1, 0], id: 'mate-1-xx' },
      { op: 'mode', mode: 'interior' },
      { op: 'cast', spell: 0, eye: [15, 1, 12], dir: [1, 0, 0], token: 't4' },
      { op: 'cast', spell: 2, eye: [15, 1, 12], dir: [1, 0, 0], token: 't5' },
      { op: 'cast', spell: 1, eye: [15, 1, 12], dir: [1, 0, 0], token: 't6' },
      { op: 'ally', spell: 2, eye: [15, 1, 12], dir: [0, 1, 0], id: 'mate-1-xx' },
      { op: 'land', spell: 0, foe: { held: true, _gs: 12 }, token: 't7' },
      { op: 'land', spell: 4, foe: { held: true, _gs: 13 } },
      { op: 'land', spell: 0, foe: { held: true, _gs: 12 }, token: 't6' },
      { op: 'land', spell: 2, foe: { held: true, _gs: 12 }, token: 't8' },
      { op: 'land', spell: 0, foe: { held: false, _gs: 12 }, token: 't8' },
      { op: 'mode', mode: 'exterior' },
      { op: 'cast', spell: 1, eye: [10, 2, 20], dir: [0, 0, 1], token: 't9' },
      { op: 'ally', spell: 2, eye: [10, 2, 20], dir: [0, 1, 0], id: 'mate-1-xx' },
      { op: 'live', live: false },
      { op: 'cast', spell: 1, eye: [10, 2, 20], dir: [0, 0, 1] },
      { op: 'raise', spell: 1, eye: [1, 0, 0], dir: [1, 0, 0] },
      { op: 'gift', token: 't1', ids: ['mate-1-xx'] },
      { op: 'rounds', frame: { t: 'fx', l: [[1, 3]] } },
      { op: 'live', live: true },
      { op: 'rounds', frame: { t: 'fx', l: [[1, 3]], f: 2 } },
      { op: 'rounds', frame: { t: 'fx', l: [[1, 3], [1, 2]] } },
      { op: 'gain', frame: { t: 'gain', h: 3, m: 2 } },
      { op: 'gain', frame: { t: 'gain' } },
      { op: 'set', set: { health: 0 } },
      { op: 'gain', frame: { t: 'gain', h: 3 } },
      { op: 'landing', frame: { t: 'harm', i: 1, dmg: 3 } },
      { op: 'landing', frame: { t: 'harm', i: 1, dmg: 3, sp: 40, sl: 3 } },
      { op: 'landing', frame: { t: 'harm', i: 1, dmg: 3, bk: 1, bh: 5, sl: 3 } },
      { op: 'welcome' },
    ]),
  ],
};

// ---------------------------------------------------------------- led

/** The terms an ask names beside its marks (gsLedHost.js ledTerms), as the world hands them to the Rust host. */
const ledTermsOf = (f) => ({
  ...(f.entity.staffBoss ? { hp: Math.max(1, Math.min(gsWire.GS_STAND_BOSS_HP_MAX, Math.round(f.entity.maxHealth) || 1)) } : {}),
  ...(ledMarks(f).lv != null ? {} : revenantAsk(f.entity)),
});

async function ledRun(name, steps, { lane = false } = {}) {
  let clock = 1000;
  const sock = fakeSocket();
  const calls = [];
  const modes = { mode: 'interior' };
  let bodyTold = true;
  let me = [10, 0, 10];
  const foeOf = (seq, feet) => ({ seq, mobileType: 100 + seq, gender: seq % 2 ? 'female' : 'male', ai: { feet, yaw: seq / 10 }, entity: { health: 10, maxHealth: 10 } });
  const all = [];
  const pool = {
    numberOf: (f) => ledNumberOf(f),
    // a fall's landing plays the revenant's door: it rises (`rise`) or kneels (`kneel`)
    land: (f, d, o) => {
      calls.push(o ? ['fall', f.seq, d, o.whole === true] : ['land', f.seq, d]);
      if (o && f.rise) f._stands = (f._stands | 0) + 1;
      else if (o && f.kneel) f.yielded = true;
    },
    blow: (f, harm) => calls.push(['blow', f.seq, harm.i]),
    sync: (f, r, byOther, mine) => calls.push(['sync', f.seq, clone(r), byOther, mine]),
    puppetOf: (owner, n, dead) => {
      const p = all.find((f) => f.puppet && f.owner === owner && f.n === n);
      if (p) p.dead = dead;
      return p ?? null;
    },
    wild: (f) => f.wildStand === true,
  };
  // a pool's list holds its puppets too; the fixture keeps them aside so a puppet is asked for by none
  pool.list = () => all.filter((f) => !f.out);
  const host = createGsLedHost(modes, {
    send: sock.send, selfId: () => 'peer-me-1', frameOf: () => (modes.mode === 'exterior' ? { to: (p) => [p[0] * 2, p[1], p[2] * 2] } : { at: [10, 0, 10] }),
    now: () => clock, log: () => {}, bodyTold: () => bodyTold, body: () => me,
    // with a lane, a held foe's body takes the server's list (gsBodyHost.js fell): it is held, and waits for its list
    lootLane: () => (lane ? { bonus: new Map(), bases: new Map() } : null), entity: lane ? { items: [] } : null,
  });
  const snap = (f) => ({
    seq: f.seq, number: ledNumberOf(f), mobile: f.mobileType, feet: f.ai.feet, yaw: f.ai.yaw ?? null, dead: !!f.dead, puppet: !!(f.puppet || f._ownFrom != null),
    kind: !!ledKind(f), female: f.gender === 'female', peaceful: f.ai.isHostile === false, wild: pool.wild(f) && !isAlly(f),
    marks: ledMarks(f), grant: ledGrant(f), terms: ledTermsOf(f), event: eventAsk(f), out: !!f.out, owner: f.owner ?? null, n: f.n ?? null,
    awaits: !!f.transient && !eventTagOf(f), owed: !!(f._grantDue && !f._grant),
    carry: !!f._gsCarry, corpse: !!f.corpse, corpseAt: f.corpseMarker?.pos ?? null,
    bodyHeld: host.door.body(f) != null, bodyRefused: f._gsBody === false, bodyUnset: f._gsBody == null,
    revId: f.entity.revenant?.id ?? null, named: namedRevenant(f.entity) ? revenantAsk(f.entity) : null,
    health: f.entity.health, stands: f._stands | 0, yielded: !!f.yielded, rank: f.entity.revenant?.rank | 0,
  });
  const records = [];
  // the world as each step left it, written only where it changed (null: as the step before left it)
  let lastFoes = '';
  for (const step of steps) {
    clock = step.at ?? clock;
    sock.sent.length = 0;
    calls.length = 0;
    let out = null;
    switch (step.op) {
      case 'welcome': host.welcome(step.on, step.room); break;
      case 'mode': modes.mode = step.mode; break;
      case 'add': all.push(Object.assign(foeOf(step.seq, step.feet), step.puppet ? { puppet: true, owner: step.owner, n: step.n } : {}, step.set ?? {})); break;
      case 'set': Object.assign(all.find((f) => f.seq === step.seq), step.set); break;
      case 'entity': Object.assign(all.find((f) => f.seq === step.seq).entity, step.set); break;
      case 'stood-as': { const e = all.find((f) => f.seq === step.seq).entity; e.revenant = step.rv; e.revStood = standTerms(step.rv); break; }
      case 'body': bodyTold = step.told; if (step.me) me = step.me; break;
      case 'sock': sock.open = step.open; break;
      case 'pump': ledDoorOf(pool); out = host.pump(clock); break;
      case 'stood': out = host.stood(step.frame); break;
      case 'foes': out = host.foes(step.data); break;
      case 'rest': out = clone(host.rest(step.data)); break;
      case 'blow': out = host.blow(step.frame); break;
      case 'harm': out = host.harm(step.frame); break;
      case 'swing': out = host.door.swing(all.find((f) => f.seq === step.seq)); break;
      case 'sent': out = host.door.sent(all.find((f) => f.seq === step.seq)); break;
      case 'stand': ledDoorOf(pool); out = host.door.stand(all.find((f) => f.seq === step.seq), pool); break;
      case 'stop': host.stop(); break;
      default: throw new Error(`led: ${step.op}`);
    }
    await flush();
    const jsKey = (v) => (v === undefined ? '~undefined' : clone(v));
    const foes = JSON.stringify(all.map(snap));
    records.push({
      step, out, sent: [...sock.sent], calls: clone(calls),
      foes: foes === lastFoes ? null : JSON.parse(foes),
      state: { live: host.live, held: all.map((f) => [f.seq, jsKey(f._gs), f._gsAsk ?? null, !!f._gsOwn, host.door.held(f)]) },
    });
    lastFoes = foes;
  }
  setLedHost(null);
  return { name, records };
}
const led = {
  scenarios: [
    await ledRun('a building: foes asked, held, reported, refused and asked again, lost asks, puppets, verdicts, gone', [
      { op: 'add', seq: 1, feet: [12, 0, 14] },
      { op: 'pump' },
      { op: 'welcome', on: true, room: 'interior:m55.3' },
      { op: 'add', seq: 2, feet: [20, 1, 30] },
      { op: 'add', seq: 3, feet: [500, 0, 500] },
      { op: 'body', told: false },
      { op: 'pump', at: 1100 },
      { op: 'body', told: true },
      { op: 'pump', at: 1200 },
      { op: 'pump', at: 1300 },
      { op: 'pump', at: 1400 },
      { op: 'stood', frame: { t: 'stood', n: 2, i: 41 } },
      { op: 'stood', frame: { t: 'stood', n: 3, no: 1 } },
      { op: 'stood', frame: { t: 'stood', n: 77, i: 5 } },
      { op: 'pump', at: 1600 },
      { op: 'pump', at: 3500 },
      { op: 'pump', at: 3700 },
      { op: 'add', seq: 9, feet: [11, 0, 11], puppet: true, owner: 'peer-aa-1', n: 4 },
      { op: 'foes', data: { k: 'interior:m55.3', x: [{ i: 41, ld: 1, an: 2, ao: 'peer-me-1', h: 8 }, { i: 50, ld: 1, an: 4, ao: 'peer-aa-1', h: 3 }, { i: 51, ld: 1, an: 6, ao: 'peer-zz-9' }, { i: 60, h: 1 }] } },
      { op: 'rest', data: { k: 'interior:m55.3', x: [{ i: 41 }, { i: 60 }, { i: 50 }] } },
      { op: 'rest', data: { k: 'interior:m55.3', x: [{ i: 60 }] } },
      { op: 'blow', frame: { t: 'blow', i: 41, xs: 1, d: 4, q: 2 } },
      { op: 'blow', frame: { t: 'blow', i: 41, xs: 1, d: 0 } },
      { op: 'blow', frame: { t: 'blow', i: 50, xs: 1, d: 2, q: 3 } },
      { op: 'blow', frame: { t: 'blow', i: 41, d: 2, q: 3 } },
      { op: 'harm', frame: { t: 'harm', i: 41, xs: 1, dmg: 3 } },
      { op: 'harm', frame: { t: 'harm', i: 41, xs: 1, dmg: 3, k: 'arrow' } },
      { op: 'harm', frame: { t: 'harm', i: 42, xs: 1, dmg: 3 } },
      { op: 'swing', seq: 2 },
      { op: 'swing', seq: 1 },
      { op: 'sent', seq: 1 },
      { op: 'sent', seq: 3 },
      { op: 'pump', at: 5000 },
      { op: 'pump', at: 5800 },
      { op: 'pump', at: 6500 },
      { op: 'stood', frame: { t: 'stood', n: 3, i: 70 } },
      { op: 'pump', at: 9000 },
      { op: 'stood', frame: { t: 'stood', n: 4, i: 71 } },
      { op: 'foes', data: { x: [{ i: 41, d: 1, v: 'peer-me-1' }, { i: 50, d: 1, v: 'peer-bb-2' }] } },
      { op: 'set', seq: 2, set: { dead: true } },
      { op: 'foes', data: { x: [{ i: 41, h: 2 }] } },
      { op: 'entity', seq: 1, set: { eliteFoe: true } },
      { op: 'pump', at: 9300 },
      { op: 'set', seq: 9, set: { out: true } },
      { op: 'pump', at: 9600 },
      { op: 'body', told: true, me: [900, 0, 900] },
      { op: 'add', seq: 4, feet: [12, 0, 12] },
      { op: 'pump', at: 9900 },
      { op: 'mode', mode: 'dungeon' },
      { op: 'pump', at: 10200 },
      { op: 'swing', seq: 1 },
      { op: 'mode', mode: 'interior' },
      { op: 'stop' },
      { op: 'pump', at: 10500 },
    ]),
    await ledRun('a cell: held in the world frame, a death with no body is away, a dungeon welcome holds none', [
      { op: 'mode', mode: 'exterior' },
      { op: 'welcome', on: true, room: 'world:100,-3' },
      { op: 'add', seq: 1, feet: [3, 0, 4] },
      { op: 'add', seq: 2, feet: [5, 0, 6] },
      { op: 'pump', at: 2000 },
      { op: 'stood', frame: { t: 'stood', n: 2, i: 8 } },
      { op: 'set', seq: 2, set: { dead: true } },
      { op: 'stood', frame: { t: 'stood', n: 3, no: 1 } },
      { op: 'pump', at: 2300 },
      { op: 'foes', data: { x: [{ i: 8, h: 4 }] } },
      { op: 'pump', at: 2600 },
      { op: 'welcome', on: false, room: 'world:100,-3' },
      { op: 'pump', at: 3000 },
      { op: 'welcome', on: true, room: 'chat:world' },
      { op: 'pump', at: 3300 },
    ]),
    await ledRun('asks paced and bounded: the reach, refusals that double to the most, lost asks and their late answers, a closed socket, a carried body', [
      { op: 'welcome', on: true, room: 'interior:m9.1' },
      { op: 'add', seq: 1, feet: [12, 0, 12] },
      { op: 'add', seq: 2, feet: [260, 0, 10] },
      { op: 'add', seq: 3, feet: [260.5, 0, 10] },
      { op: 'pump', at: 1000 },
      { op: 'pump', at: 1199 },
      { op: 'pump', at: 1200 },
      { op: 'stood', at: 1300, frame: { t: 'stood', n: 2, no: 1 } },
      { op: 'pump', at: 3100 },
      { op: 'pump', at: 3300 },
      { op: 'stood', frame: { t: 'stood', n: 2, no: 1 } },
      { op: 'pump', at: 6000 },
      { op: 'pump', at: 6200 },
      { op: 'stood', at: 6300, frame: { t: 'stood', n: 3, i: 31 } },
      { op: 'stood', frame: { t: 'stood', n: 3, i: 31 } },
      { op: 'pump', at: 7300 },
      { op: 'stood', frame: { t: 'stood', n: 2, no: 1 } },
      { op: 'pump', at: 15300 },
      { op: 'stood', frame: { t: 'stood', n: 2, no: 1 } },
      { op: 'pump', at: 31300 },
      { op: 'stood', frame: { t: 'stood', n: 2, no: 1 } },
      { op: 'pump', at: 61299 },
      { op: 'pump', at: 61300 },
      { op: 'stood', frame: { t: 'stood', n: 2, i: 1e16 } },
      { op: 'stood', frame: { t: 'stood', n: 3, i: 1e300 } },
      { op: 'pump', at: 61500 },
      { op: 'pump', at: 67000 },
      { op: 'stood', frame: { t: 'stood', n: 3, i: 1e16 } },
      { op: 'stood', frame: { t: 'stood', n: 2, no: 1 } },
      { op: 'sock', open: false },
      { op: 'add', seq: 4, feet: [13, 0, 11] },
      { op: 'add', seq: 5, feet: [11, 0, 13], set: { dead: true, _gsCarry: true, corpseMarker: { pos: [14, 1, 14] } } },
      { op: 'pump', at: 67200 },
      { op: 'sock', open: true },
      { op: 'pump', at: 67400 },
      { op: 'stood', frame: { t: 'stood', n: 6, no: 1 } },
      { op: 'stood', frame: { t: 'stood', n: 5, i: 33 } },
      { op: 'pump', at: 67600 },
      { op: 'welcome', on: true, room: 'interior:m9.1' },
      { op: 'pump', at: 67800 },
      { op: 'stood', frame: { t: 'stood', n: 6, i: 34 } },
      { op: 'pump', at: 68000 },
    ]),
    await ledRun('hostile frames: odd numbers and odd ids, held as the JS keys them', [
      { op: 'welcome', on: true, room: 'interior:m1.1' },
      { op: 'add', seq: 1, feet: [12, 0, 12] },
      { op: 'add', seq: 2, feet: [14, 0, 14] },
      { op: 'pump', at: 1000 },
      { op: 'stood', frame: { t: 'stood', n: '2', i: 41 } },
      { op: 'stood', frame: { t: 'stood', n: 2.5, i: 41 } },
      { op: 'stood', frame: null },
      { op: 'stood', frame: { t: 'stood', n: 3, i: 0 } },
      { op: 'foes', data: null },
      { op: 'foes', data: { x: 5 } },
      { op: 'foes', data: { x: [null, 5, { ld: 1 }, { i: '77', ld: 1, an: 2, ao: 'peer-me-1', h: 4 }, { i: 50, ld: 1, an: 1e20, ao: 'peer-x-1' }, { i: 51, ld: 1, an: 2, ao: '' }, { i: 52, ld: 1, an: 2, ao: 5 }, { i: 53, ld: true, an: 2, ao: 'peer-me-1' }] } },
      { op: 'rest', data: { x: [{ i: '77' }, {}, { i: 5 }, { i: 77 }] } },
      { op: 'pump', at: 1200 },
      { op: 'swing', seq: 1 },
      { op: 'sent', seq: 1 },
      { op: 'blow', frame: { t: 'blow', i: '77', xs: 1, d: 3, q: 1 } },
      { op: 'stood', frame: { t: 'stood', n: 3, i: 1e16 } },
      { op: 'pump', at: 1400 },
      { op: 'swing', seq: 2 },
      { op: 'foes', data: { x: [{ i: 1e16, h: 2, d: 1, v: '' }, { i: '77', d: 1, v: 'peer-me-1' }] } },
      { op: 'foes', data: { x: [{ ld: 1, an: 2, ao: 'peer-me-1' }] } },
      { op: 'foes', data: { x: [{ i: null, ld: 1, an: 2, ao: 'peer-me-1' }] } },
      { op: 'pump', at: 1600 },
      { op: 'swing', seq: 1 },
      { op: 'set', seq: 1, set: { out: true } },
      { op: 'pump', at: 1800 },
      { op: 'pump', at: 2000 },
      { op: 'blow', frame: { t: 'blow', i: 77, xs: 1, d: -1 } },
      { op: 'blow', frame: { t: 'blow', i: 77, xs: 1, d: 2, q: 0 } },
      { op: 'harm', frame: { t: 'harm', i: 77, xs: 1, dmg: 2, k: 'bolt' } },
      { op: 'harm', frame: { t: 'harm', i: 77, xs: 2, dmg: 2 } },
      { op: 'welcome', on: true, room: 'interior:m1.1' },
      { op: 'pump', at: 2200 },
    ]),
    await ledRun('revenants: stood, named after the hold, a fall and its fate, a word said again, a name changed', [
      { op: 'welcome', on: true, room: 'interior:m2.2' },
      { op: 'add', seq: 1, feet: [12, 0, 12], set: { rise: true } },
      { op: 'stood-as', seq: 1, rv: { id: 'rv-s', rank: 2 } },
      { op: 'add', seq: 2, feet: [13, 0, 13], set: { kneel: true } },
      { op: 'entity', seq: 2, set: { revenant: { id: 'rv-n', rank: 9 } } },
      { op: 'add', seq: 3, feet: [14, 0, 14] },
      { op: 'pump', at: 1000 },
      { op: 'stood', frame: { t: 'stood', n: 2, i: 11 } },
      { op: 'stood', frame: { t: 'stood', n: 3, i: 12 } },
      { op: 'stood', frame: { t: 'stood', n: 4, i: 13 } },
      { op: 'pump', at: 1200 },
      { op: 'entity', seq: 3, set: { revenant: { id: 'rv-3', rank: 1 } } },
      { op: 'pump', at: 1400 },
      { op: 'blow', frame: { t: 'blow', i: 11, xs: 1, d: 50, q: 5 } },
      { op: 'blow', frame: { t: 'blow', i: 13, xs: 1, d: 4, q: 6 } },
      { op: 'blow', frame: { t: 'blow', i: 13, xs: 1, d: 50, sp: 2 } },
      { op: 'foes', data: { x: [{ i: 11, dn: 1, sn: 0, h: 1 }] } },
      { op: 'foes', data: { x: [{ i: 11, dn: 1, sn: 0, h: 1 }] } },
      { op: 'foes', data: { x: [{ i: 12, dn: 2, sn: 0 }, { i: 13, dn: 1, sn: 1 }] } },
      { op: 'foes', data: { x: [{ i: 13, dn: 1, sn: 1 }] } },
      { op: 'sock', open: false },
      { op: 'foes', data: { x: [{ i: 11, dn: 1, sn: 1 }] } },
      { op: 'sock', open: true },
      { op: 'foes', data: { x: [{ i: 11, dn: 1, sn: 1 }] } },
      { op: 'foes', data: { x: [{ i: 11, dn: 1, sn: 1.5, h: 3 }, { i: 11, dn: 0, sn: 2, h: 4 }, { i: 11, dn: '', sn: 2, h: 5 }] } },
      { op: 'set', seq: 2, set: { dead: true } },
      { op: 'foes', data: { x: [{ i: 12, dn: 1, sn: 3, h: 4 }] } },
      { op: 'entity', seq: 3, set: { revenant: { id: 'rv-x', rank: 1 } } },
      { op: 'pump', at: 1600 },
      { op: 'foes', data: { x: [{ i: 13, h: 4 }] } },
    ]),
    await ledRun('asks that wait: an event tag, a grant owed, a wild and peaceful stand, a tag changed after the hold', [
      { op: 'welcome', on: true, room: 'interior:m4.4' },
      { op: 'add', seq: 1, feet: [12, 0, 12], set: { transient: true } },
      { op: 'add', seq: 2, feet: [13, 0, 13], set: { _grantDue: true } },
      { op: 'add', seq: 3, feet: [14, 0, 14], set: { wildStand: true, ai: { feet: [14, 0, 14], isHostile: false } } },
      { op: 'add', seq: 4, feet: [15, 0, 15], set: { eventTag: 'star:7', eventChief: true } },
      { op: 'stand', seq: 1 },
      { op: 'stand', seq: 1 },
      { op: 'pump', at: 1000 },
      { op: 'set', seq: 2, set: { _grantDue: false } },
      { op: 'pump', at: 1200 },
      { op: 'stood', frame: { t: 'stood', n: 2, i: 61 } },
      { op: 'stood', frame: { t: 'stood', n: 5, i: 64 } },
      { op: 'set', seq: 4, set: { eventTag: 'star:8' } },
      { op: 'pump', at: 1400 },
      { op: 'stand', seq: 4 },
      { op: 'pump', at: 6200 },
      { op: 'pump', at: 6400 },
      { op: 'stood', frame: { t: 'stood', n: 4, i: 61 } },
      { op: 'stood', frame: { t: 'stood', n: 3, i: 62 } },
    ]),
    await ledRun('bodies with a loot lane: a held foe dead by the server keeps its body held', [
      { op: 'welcome', on: true, room: 'interior:m3.3' },
      { op: 'add', seq: 1, feet: [12, 0, 12] },
      { op: 'add', seq: 2, feet: [11, 0, 11], puppet: true, owner: 'peer-aa-1', n: 4 },
      { op: 'pump', at: 1000 },
      { op: 'stood', frame: { t: 'stood', n: 2, i: 21 } },
      { op: 'foes', data: { x: [{ i: 21, ld: 1, an: 2, ao: 'peer-me-1', h: 5 }, { i: 22, ld: 1, an: 4, ao: 'peer-aa-1', h: 3 }] } },
      { op: 'foes', data: { x: [{ i: 21, d: 1, v: 'peer-me-1' }, { i: 22, d: 1, v: 'peer-bb-2' }] } },
      { op: 'set', seq: 1, set: { dead: true, corpse: true } },
      { op: 'set', seq: 2, set: { dead: true, corpse: true } },
      { op: 'pump', at: 1200 },
      { op: 'pump', at: 1400 },
      { op: 'set', seq: 1, set: { out: true } },
      { op: 'pump', at: 1600 },
    ], { lane: true }),
    await ledRun('a dungeon: many held foes reported in frames of GS_LED_MAX, their records kept from the stream', [
      { op: 'mode', mode: 'dungeon' },
      { op: 'welcome', on: true, room: 'dungeon:d1' },
      ...Array.from({ length: 17 }, (_, k) => ({ op: 'add', seq: k + 1, feet: [10 + k / 4, 0, 10] })),
      { op: 'pump', at: 1000 },
      { op: 'foes', data: { x: Array.from({ length: 17 }, (_, k) => ({ i: 200 + k, ld: 1, an: k + 2, ao: 'peer-me-1' })) } },
      { op: 'rest', data: { x: [{ i: 200 }, { i: 216 }, { i: 999 }] } },
      { op: 'rest', data: { x: [{ i: 999 }] } },
      { op: 'pump', at: 1200 },
    ]),
  ],
};

writeFileSync(join(OUT, 'gshosts.json'), JSON.stringify({
  constants: {
    GS_FOES_MS: gsWire.GS_FOES_MS, GS_FOE_OWNER: gsWire.GS_FOE_OWNER, GS_VIT_REPORT_MS: gsWire.GS_VIT_REPORT_MS, GS_RISE_SAY_MS: gsWire.GS_RISE_SAY_MS,
    WEAR_LOOK_MS, SERVED_COSTS_KEPT, LED_REPORT_MS, LED_ASK_AGAIN_MS, LED_ASK_LOST_MS, GS_LED_MAX: gsWire.GS_LED_MAX,
  },
  vitals, foes, loot, wear, magic, led,
}));
