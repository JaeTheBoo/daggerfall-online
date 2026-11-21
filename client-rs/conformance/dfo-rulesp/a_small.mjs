// src/systems/item/craftDoor.js craftDoorPresses / craftDoorServed, src/scenes/quest/questBridge.js gameStartQuests and
// src/scenes/wagon/wagonWardenHost.js createWagonWarden's keptWord against the Rust (crates/dfo-rulesp craft_door,
// start_quests, kept_word).
const src = '../../../src/';
const CD = await import(`${src}systems/item/craftDoor.js`);
const { gameStartQuests } = await import(`${src}scenes/quest/questBridge.js`);
const { START_QUESTS } = await import(`${src}systems/starts/starts.js`);
const { createWagonWarden } = await import(`${src}scenes/wagon/wagonWardenHost.js`);
const { rulespCases, mulberry32 } = await import('./cases.mjs');

const { add, write } = rulespCases();
const rng = mulberry32(10);
const pick = (a) => a[Math.floor(rng() * a.length)];

// ---- craftDoorPresses: no door, a door not served, a door served ----
for (const door of ['none', 'shut', 'served']) {
  CD.setCraftDoor(door === 'none' ? null : { served: () => door === 'served', presses: (d) => ({ asked: d }) });
  add('craftDoor', [door, 7], [CD.craftDoorServed(), CD.craftDoorPresses(7)]);
}

// ---- gameStartQuests: undefined is the default; anything else is read through String() ----
const starts = [undefined, null, 5, '', 'xyz', ...START_QUESTS, ...START_QUESTS.map((s) => s.toLowerCase()), ' _STARTHD'];
for (const s of starts) add('gameStartQuests', [s === undefined ? '#undefined' : s === null ? 'null' : String(s)], [...gameStartQuests(s)]);

// ---- keptWord ----
const toWire = (s) => [s[0] * 10 + 3, s[1], s[2] * 10 - 7];
const toScene = (w) => [(w[0] - 3) / 10, w[1], (w[2] + 7) / 10];
for (let n = 0; n < 400; n++) {
  const kept = new Map();
  const ks = ['a', 'b', 'c'];
  for (let i = 0; i < 3; i++) if (rng() < 0.4) kept.set(`x${i}`, { k: pick(ks), y: pick([1, 2, 3, '1']) });
  const playing = rng() < 0.15 ? `kept:${pick(ks)}` : null;
  const street = rng() < 0.9;
  const owner = pick(['own1', 'own2', null]);
  const snaps = {};
  for (const id of ['live1', 'own1', 'own2']) {
    if (rng() < 0.2) continue;
    snaps[id] = { at: [Math.round(rng() * 400) - 200, 5, Math.round(rng() * 400) - 200] };
  }
  const eye = rng() < 0.1 ? null : [Math.round(rng() * 300) - 150, 2, Math.round(rng() * 300) - 150];
  const asked = [];
  const hcc = {
    kept,
    keptOwner: (k) => owner,
    teamSnapshot: (id, horse) => {
      asked.push([id, horse]);
      return snaps[id] ? { ...snaps[id], id } : null;
    },
  };
  let started = null;
  const shows = { playing: (k) => k === playing, start: (o) => { started = o; return true; } };
  const ww = createWagonWarden({ hcc, runtime: () => null, shows, online: () => null, toWire, toScene, townAt: () => undefined, eye: () => eye, street: () => street });
  const w = rng() < 0.85 ? [0, Math.round(rng() * 4000) - 2000, 0, Math.round(rng() * 4000) - 2000] : 'x';
  const r = {
    ly: rng() < 0.9 ? [Math.round(rng() * 100), Math.round(rng() * 100)] : 'x',
    w,
    ...(rng() < 0.5 ? { h: [Math.round(rng() * 4000) - 2000, 0, Math.round(rng() * 4000) - 2000] } : {}),
  };
  const e = rng() < 0.05 ? null : { k: rng() < 0.95 ? pick(ks) : 5, y: pick([1, 2, 3, NaN]), r: rng() < 0.97 ? r : null, ...(rng() < 0.7 ? { id: pick(['live1', 'own2']) } : {}) };
  // the live snapshot's own wire spot sits on the record's spot now and then
  if (e?.r && Array.isArray(e.r.w) && snaps.live1?.at && rng() < 0.4) snaps.live1.at = toScene([e.r.w[1] + 100, 0, e.r.w[3] - 100]);
  const out = ww.keptWord('room', e);
  const host = { kept: [...kept.values()], playing, street, owner, snaps, eye };
  add('keptWord', [host, e], [out, asked, started && { key: started.key, owners: started.owners, snap: started.snap.id, origin: started.origin, landing: started.landing }]);
}

console.log(`a_small: ${write('a_small.json')} cases`);
