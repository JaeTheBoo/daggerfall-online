// deepWatersFish.js createDeepWatersFish (with deepWatersEncounters.js's fish and foe spawners and the pulse, and
// passiveFish.js's swim) against the Rust (crates/dfo-rulesh deep_fish, fish_swim). Every call the JS makes of its
// world is taped in order with its arguments and answer; the Rust replays the tape and the recorded rolls, and must
// hold the same fish, where they swim, and the same counts each frame. Also trySpawnTreasureGuards.
const src = '../../../src/';
const { createDeepWatersFish } = await import(`${src}scenes/deepWater/deepWatersFish.js`);
const { createEnemySpawner, trySpawnTreasureGuards, clampMaxLiveFish } = await import(`${src}scenes/deepWater/deepWatersEncounters.js`);
const { PASSIVE_FISH_SPECIES } = await import(`${src}world/passiveFish.js`);
const { rulesCases, mulberry32, recorder } = await import('./cases.mjs');

const T = 819.2;
let total = 0;
const { add, write } = rulesCases();
for (const run of [1, 2]) {
  const seed = 700 + run;
  const world = mulberry32(seed * 13);
  const { roll, rolls } = recorder(seed);
  const tape = [];
  const rec = (name, args, answer) => {
    tape.push([name, args, answer === undefined ? null : answer]);
    return answer;
  };
  const far = run === 1 ? 1.5e6 : 0;
  let fishSettings = { frequency: [3, 1.5, 6][run], maxLive: [24, 12, 30][run], waterDepth: 200 };
  let enemySettings = { on: true, frequency: 0.5, maxLive: [3, 2, 4][run], waterDepth: 200 };
  let heavy = true, context = true, attempts = 4, pos = [far + 400, -20, far + 400];
  const column = (x, z) => {
    const depth = 30 + 25 * Math.sin((x - far) * 0.013) + 20 * Math.cos((z - far) * 0.011);
    if (depth < 0.5) return null;
    const px = Math.floor(x / T), pz = Math.floor(z / T);
    return { oceanY: 0, seafloorY: -depth, depth, entry: (px + pz) % 5 === 4 ? null : `${px},${pz}` };
  };
  const objs = new Map();
  let nextId = 0;
  const foe = (p) => {
    const id = ++nextId;
    const o = { p: [...p], gone: false };
    objs.set(id, o);
    return {
      id,
      destroyed: () => rec('destroyed', [id], o.gone),
      position: () => rec('position', [id], o.p),
      destroy: () => { rec('destroy', [id]); o.gone = true; },
      hide: () => rec('hide', [id]),
    };
  };
  const dwEnemies = createEnemySpawner({
    settings: () => rec('enemySettings', [], { ...enemySettings }),
    spawnEnemy: ({ pos: p, type }, failed) => {
      rec('spawnEnemy', [p, type], null);
      if (world() < 0.1) return null;
      const f = foe(p);
      tape[tape.length - 1][2] = f.id;
      if (world() < 0.2) laterFail.push([f.id, failed]);
      return f;
    },
    pixelOrigin: (e) => { const [a, b] = e.split(',').map(Number); return rec('pixelOrigin', [e], [a * T, 0, b * T]); },
  });
  const laterFail = [];
  const fish = createDeepWatersFish({
    settings: () => rec('settings', [], { ...fishSettings }),
    canRunHeavy: () => rec('canRunHeavy', [], heavy),
    exteriorWaterContext: () => rec('exteriorWaterContext', [], context),
    playerPosition: () => rec('playerPosition', [], pos ? [...pos] : null),
    loadedPixels: () => {
      const px = Math.floor(pos ? pos[0] / T : 0), pz = Math.floor(pos ? pos[2] / T : 0);
      const out = [];
      for (let a = -1; a <= 1; a++) for (let b = -1; b <= 1; b++) out.push(`${px + a},${pz + b}`);
      return rec('loadedPixels', [], out);
    },
    isWaterPixel: (e) => rec('isWaterPixel', [e], !e.endsWith(',7')),
    pixelOrigin: (e) => { const [a, b] = e.split(',').map(Number); return rec('pixelOrigin', [e], [a * T, 0, b * T]); },
    keyOf: (e) => rec('keyOf', [e], `k${e}`),
    climateIndexOf: (e) => rec('climateIndexOf', [e], e == null ? null : 223 + (e.length % 9)),
    pictures: {
      loaded: (s) => rec('loaded', [s.templateIndex], s.templateIndex !== 9003 || run !== 0),
      spawnable: () => rec('spawnable', [], PASSIVE_FISH_SPECIES.filter((s) => s.spawnWeight > 0 && (run !== 2 || s.templateIndex !== 9005)).map((s) => s.templateIndex))
        .map((t) => PASSIVE_FISH_SPECIES.find((s) => s.templateIndex === t)),
    },
    makeItem: (s) => rec('makeItem', [s.templateIndex], world() < 0.05 ? null : { t: s.templateIndex }) && { t: s.templateIndex },
    updateInventoryState: () => rec('updateInventoryState', []),
    roll,
    enemies: { spawner: dwEnemies, canPopulate: dwEnemies.canPopulate, get attempts() { return rec('attempts', [], attempts); } },
  });
  const frames = [];
  for (let n = 0; n < 56; n++) {
    const t = n * 0.08;
    if (pos) pos = [pos[0] + 3 * Math.sin(n * 0.1 + run), -20 + 3 * Math.sin(n * 0.3), pos[2] + 3 * Math.cos(n * 0.07)];
    if (n === 20) heavy = false;
    if (n === 22) heavy = true;
    if (n === 30) context = false;
    if (n === 46) context = true;
    if (n === 40) attempts = 0;
    if (n === 45) { attempts = 4; tape.push(['dropPending', [], null]); dwEnemies.dropPending(); }
    if (n === 50) enemySettings = { ...enemySettings, on: false };
    if (n === 52) fishSettings = { ...fishSettings, maxLive: 6 };
    if (n === 47 && run === 1) pos = [far + 400 + 3 * T, -20, far + 400];
    for (const o of fish.fishes) if (o.loot.items.length && world() < 0.03) { tape.push(['take', [o.key], null]); o.loot.items.length = 0; }
    while (laterFail.length && world() < 0.5) { const [id, failed] = laterFail.shift(); tape.push(['failed', [id], null]); failed(); }
    for (const o of objs.values()) if (!o.gone && world() < 0.02) o.gone = true;
    if (n === 35) { const v = [world() * 10 - 5, 0, world() * 10 - 5]; tape.push(['offset', [v], null]); fish.offsetAll(v); }
    if (n === 53) { tape.push(['reset', [], null]); fish.reset(); }
    const f = {
      time: t, dt: 0.08, frame: n, roll, playerPos: pos ?? [0, 0, 0], visibleDistance: 60,
      column: (x, z) => rec('column', [x, z], column(x, z)),
      renderedSeafloorY: (c, x, z) => rec('rendered', [x, z], c.seafloorY + 0.2 * Math.sin(x)),
      raycast: (o, d, m) => rec('raycast', [o, d, m], world() < 0.3 ? { normal: [0, 0, -1] } : null),
    };
    tape.push(['pump', [t, 0.08, n, f.playerPos, 60], null]);
    fish.pump(f);
    frames.push({
      ...fish.debug, foes: dwEnemies.liveCount, foesPending: dwEnemies.pendingCount,
      fish: fish.fishes.map((o) => [o.key, [...o.fish.position], o.fish.visible, o.active, o.size.w, o.size.h]),
    });
  }
  add('run', [tape, rolls], frames);
}
total += write('c_deep_fish.json');

// trySpawnTreasureGuards: a wreck's guards, taped.
const g = rulesCases();
for (let k = 0; k < 24; k++) {
  const world = mulberry32(5000 + k);
  const { roll, rolls } = recorder(6000 + k);
  const tape = [];
  const rec = (name, args, answer) => { tape.push([name, args, answer === undefined ? null : answer]); return answer; };
  const f = {
    roll,
    column: (x, z) => { const d = 20 + 30 * Math.sin(x * 0.05) * Math.cos(z * 0.04); return rec('column', [x, z], d < 1 ? null : { oceanY: 0, seafloorY: -d, depth: d, entry: `e${Math.floor(x / 50)}` }); },
    renderedSeafloorY: (c, x, z) => rec('rendered', [x, z], c.seafloorY),
  };
  const centre = [k * 37.1, -30, k * -11.3];
  const view = k % 4 === 0 ? null : { forward: [Math.sin(k), 0, Math.cos(k)], revealDistance: 20, viewport: (p) => rec('viewport', [p], [world(), world(), world() - 0.3]) };
  const o = {
    f, centre, settings: { on: k % 9 !== 8, frequency: 0.2 + (k % 5) * 0.2, waterDepth: 100 }, canRunHeavy: k % 11 !== 10,
    playerPos: k % 13 === 12 ? null : [centre[0] + 15, -10, centre[2] - 20], vision: 35, view,
    spawnGuard: ({ pos: p, type, team, entry }) => rec('spawnGuard', [p, type, team, entry], world() < 0.85),
  };
  const n = trySpawnTreasureGuards(o);
  g.add('guards', [{ centre, settings: o.settings, canRunHeavy: o.canRunHeavy, playerPos: o.playerPos, vision: 35, view: view && { forward: view.forward, revealDistance: 20 } }, tape, rolls], n);
}
for (const v of [-3, 0, 1.9, 500, 1080, 5000, NaN, 2 ** 32 + 7]) g.add('clampMaxLiveFish', [v], clampMaxLiveFish(v));
total += g.write('c_guards.json');
console.log(`c_deep_fish: ${total} cases`);
