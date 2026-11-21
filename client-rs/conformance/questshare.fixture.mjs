// Quest sharing with the party, through the JS quest engine, for crates/dfo-quest to reproduce:
//   fixtures/questshare/run.json   two machines - a sender (S) and a receiver (R) - pass real quest frames through a
//                                  scripted run: a share, a held answer, progress on each side kept in step, a final
//                                  that ends the partner's copy, and the refusals (done, questline, main quest, guild,
//                                  already holding, the repute gate online, a forged envelope from another build).
// Each step writes the frame the hub hands on (as a digest), the receipt's result and its refusal text, and both
// machines' saves (digests). Draws are written as their site names (run-length coded) with the seed, as questsave's.
import { mkdirSync, readFileSync, readdirSync, writeFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { QuestMachine } from '../../src/systems/quest/machine.js';
import { loadQuestTables } from '../../src/systems/quest/tables.js';
import { resetUid } from '../../src/systems/quest/quest.js';
import { prepareQuestShare, prepareShareData, receiveSharedQuest, shareRefusalText } from '../../src/systems/quest/questShare.js';

const here = dirname(fileURLToPath(import.meta.url));
const root = join(here, '..', '..');
const out = join(here, 'fixtures', 'questshare');
mkdirSync(out, { recursive: true });
const read = (p) => readFileSync(join(root, p), 'utf8').replace(/^﻿/, '');

{
  const sources = {};
  for (const f of readdirSync(join(root, 'vendor/dfu-quests/Tables'))) {
    if (f.endsWith('.txt')) sources[f.replace('.txt', '')] = read(join('vendor/dfu-quests/Tables', f));
  }
  loadQuestTables(sources);
}

const quiet = (fn) => {
  const { warn, log } = console;
  console.warn = () => {};
  console.log = () => {};
  try {
    return fn();
  } finally {
    console.warn = warn;
    console.log = log;
  }
};

function mulberry32(seed) {
  let a = seed >>> 0;
  return () => {
    a = (a + 0x6d2b79f5) >>> 0;
    let t = a;
    t = Math.imul(t ^ (t >>> 15), t | 1);
    t ^= t + Math.imul(t ^ (t >>> 7), t | 61);
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
}

function drawSite() {
  for (const line of new Error().stack.split('\n').slice(2)) {
    const m = /at (?:[A-Za-z0-9_$]+\.)?([A-Za-z0-9_$<>]+) .*systems\/quest\/([A-Za-z]+)\.js/.exec(line);
    if (m) return `${m[2]}.${m[1]}`;
  }
  return 'other';
}

const canonical = (v) =>
  Array.isArray(v)
    ? `[${v.map(canonical).join(',')}]`
    : v && typeof v === 'object'
      ? `{${Object.keys(v)
          .sort()
          .filter((k) => v[k] !== undefined)
          .map((k) => `${JSON.stringify(k)}:${canonical(v[k])}`)
          .join(',')}}`
      : JSON.stringify(v ?? null);

function digest(v) {
  let h = 0xcbf29ce484222325n;
  for (const b of Buffer.from(canonical(v), 'utf8')) h = ((h ^ BigInt(b)) * 0x100000001b3n) & 0xffffffffffffffffn;
  return `fnv:${h.toString(16).padStart(16, '0')}`;
}

function rle(sites) {
  const o = [];
  for (const s of sites) {
    const last = o[o.length - 1];
    if (last && last[0] === s) last[1]++;
    else o.push([s, 1]);
  }
  return o;
}

const SEED = 777;
const ACCT = { S: 'sender01', R: 'receiver2' };
// The catalog rows the receiver's lists answer (questLists.findQuestMeta): one guild quest of the Mages.
const META = { M0B00Y16: { scope: 'guild', group: 10, quest: { name: 'M0B00Y16', membership: 'M', oneTime: false } } };

const STEPS = [
  ['start', 'S', 'A0C01Y01'],
  ['tick', 'S', 2],
  ['share', 'S', 'A0C01Y01'],
  ['tick', 'R', 2],
  ['sync', 'R', 'A0C01Y01'],
  ['click', 'R', 'A0C01Y01', 'qgiver'],
  ['tick', 'R', 2],
  ['sync', 'R', 'A0C01Y01'],
  ['kill', 'S', 'A0C01Y01', 'villains'],
  ['kill', 'S', 'A0C01Y01', 'villains'],
  ['tick', 'S', 2],
  ['sync', 'S', 'A0C01Y01'],
  ['tick', 'R', 2],
  ['sync', 'R', 'A0C01Y01'],
  ['advance', 2 * 86400],
  ['tick', 'S', 3],
  ['final', 'S'],
  ['tick', 'R', 3],
  ['reshare', 'S', 'A0C01Y01'],
  ['raw', 'S', 'QLIF01'],
  ['raw', 'S', 'S0000001'],
  ['start', 'S', 'M0B00Y16'],
  ['share', 'S', 'M0B00Y16'],
  ['start', 'R', 'M0B00Y16'],
  ['share', 'S', 'M0B00Y16'],
  ['start', 'S', 'N0B10Y03'],
  ['online', true],
  ['share', 'S', 'N0B10Y03'],
  ['online', false],
  ['skew', 'S', 'N0B10Y03'],
  ['share', 'S', 'N0B10Y03'],
  ['tick', 'R', 2],
];

function scenario() {
  resetUid();
  const clock = { now: 0 };
  const sites = [];
  const next = mulberry32(SEED);
  const random = Math.random;
  Math.random = () => {
    sites.push(drawSite());
    return next();
  };
  const crypto = globalThis.crypto;
  let shareIds = 0;
  Object.defineProperty(globalThis, 'crypto', {
    value: { randomUUID: () => `share-${++shareIds}` },
    configurable: true,
    writable: true,
  });
  const items = {};
  const sourceOf = (n) => {
    try {
      return read(`vendor/dfu-quests/Quests/${n}.txt`).split(/\r?\n/);
    } catch {
      return null;
    }
  };
  const machineOf = () => {
    const m = new QuestMachine({
      nowSeconds: () => clock.now,
      showPrompt: () => false,
      getQuestSourceLines: sourceOf,
      getReputation: () => 0,
    });
    const parse = m.parser.parse.bind(m.parser);
    m.parser.parse = (...args) => {
      const q = parse(...args);
      for (const r of q.resources.values())
        if (r.isItem && r.daggerfallUnityItem) items[`${q.uid}:${r.symbol.name}`] = structuredClone(r.daggerfallUnityItem);
      return q;
    };
    return m;
  };
  const machines = { S: machineOf(), R: machineOf() };
  const lists = {
    findQuestMeta: (n) => META[n] ?? null,
    hasAcceptedOneTime: () => false,
    markOneTimeAccepted: () => {},
  };
  const other = (side) => (side === 'S' ? 'R' : 'S');
  const named = (side, n) =>
    [...machines[side].quests.values()].find((q) => q.questName === n && !q.questTombstoned) ?? null;
  const save = (m) => JSON.parse(JSON.stringify(m.getSaveData()));
  const said = (r) => ({
    ok: !!r.ok,
    reason: r.reason ?? null,
    quest: r.quest?.uid ?? null,
    resync: !!r.resync,
    held: !!r.held,
    quiet: !!r.quiet,
    guild: r.guild ?? null,
    need: r.need ?? null,
  });
  /** The hub hands `frame` on to the other side, which takes it. */
  const deliver = (from, frame) => {
    const hub = { t: 'quest', acct: ACCT[from], name: from === 'S' ? 'Ann' : 'Bo', quest: frame.quest };
    const to = other(from);
    const r = receiveSharedQuest(machines[to], lists, hub.quest.questName, hub.quest.data, {
      from: hub.acct,
      online: false,
      memberships: {},
    });
    return { hub, result: said(r), text: shareRefusalText(r, hub.quest.data.build) };
  };
  const frameOf = (p, extra = {}) => ({
    t: 'quest',
    quest: { questName: p.questName, displayName: p.displayName, data: { ...p.data, ...extra } },
  });
  const trace = [];
  const location = globalThis.location;
  try {
    for (const step of STEPS) {
      const [op, side, name, sym] = step;
      const m = machines[side];
      let got = null;
      quiet(() => {
        switch (op) {
          case 'start': {
            const q = m.parseQuestForLists(sourceOf(name), 0, { headless: true });
            let mapId = 1;
            for (const r of q.resources.values()) {
              if (!r.isPlace) continue;
              r.siteDetails = {
                siteType: 2,
                mapId: mapId++,
                buildingKey: 0,
                magicNumberIndex: 0,
                questSpawnMarkers: [{ targetResources: null }],
                questItemMarkers: [{ targetResources: null }],
                selectedMarker: { targetResources: null },
              };
            }
            m.startQuestImmediate(q);
            got = { result: q.uid };
            break;
          }
          case 'tick':
            for (let i = 0; i < name; i++) m.tick();
            break;
          case 'advance':
            clock.now += side;
            break;
          case 'online':
            globalThis.location = side ? { search: '?online=1' } : location;
            break;
          case 'click':
            named(side, name)?.resources.get(sym)?.setPlayerClicked();
            break;
          case 'kill': {
            const r = named(side, name)?.resources.get(sym);
            r?.setInjured();
            m.tick();
            r?.incrementKills();
            break;
          }
          case 'share':
          case 'sync':
          case 'reshare':
          case 'skew': {
            const q = named(side, name) ?? [...m.quests.values()].find((x) => x.questName === name);
            const p = prepareQuestShare(m, q?.uid);
            if (!p.ok) {
              got = { result: { ok: false, reason: p.reason } };
              break;
            }
            const frame = frameOf(p, op === 'sync' ? { sync: 1 } : {});
            if (op === 'skew') {
              frame.quest.data.build = '0ld0ld0ld0ld';
              frame.quest.data.tasks = frame.quest.data.tasks.slice(1);
            }
            if (op === 'share') m.markQuestShared(name);
            got = deliver(side, frame);
            break;
          }
          case 'raw': {
            const p = prepareShareData({ questName: name });
            got = { sent: p.reason ?? null, ...deliver(side, { t: 'quest', quest: { questName: name, displayName: '', data: { questName: name } } }) };
            break;
          }
          case 'final': {
            const data = m.nextFinishedShare();
            const p = prepareShareData(data);
            got = p.ok ? deliver(side, frameOf(p, { sync: 1, final: 1 })) : { result: { ok: false, reason: p.reason } };
            if (data) m.settleFinishedShare(data);
            break;
          }
          default:
            throw new Error(op);
        }
      });
      trace.push({
        frame: got?.hub ? digest(got.hub) : null,
        sent: got?.sent ?? null,
        result: got?.result ?? null,
        text: got?.text ?? null,
        S: digest(save(machines.S)),
        R: digest(save(machines.R)),
      });
    }
  } finally {
    Math.random = random;
    Object.defineProperty(globalThis, 'crypto', { value: crypto, configurable: true, writable: true });
    globalThis.location = location;
  }
  return { seed: SEED, accts: ACCT, meta: META, steps: STEPS, draws: rle(sites), items, trace };
}

writeFileSync(join(out, 'run.json'), JSON.stringify(scenario()));
