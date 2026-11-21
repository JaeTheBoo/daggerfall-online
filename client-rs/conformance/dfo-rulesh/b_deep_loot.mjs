// deepWatersLoot.js createUnderwaterLoot against the Rust (crates/dfo-rulesh deep_loot). Every call the pulse makes of
// its world is taped in order with its arguments and its answer; the Rust replays the tape (each call's arguments must
// match bit for bit) and the recorded rolls, and must end with the same state each frame. The sea is a made-up one
// (a column's depth off sines of its point); its piles and batches die now and then from outside.
const src = '../../../src/';
const { createUnderwaterLoot } = await import(`${src}scenes/deepWater/deepWatersLoot.js`);
const { rulesCases, mulberry32, recorder } = await import('./cases.mjs');

let total = 0;
for (const part of [0, 1]) {
  const { add, write } = rulesCases();
  for (const run of [0, 1, 3]) {
    const seed = 900 + part * 10 + run;
    const world = mulberry32(seed * 7);
    const { roll, rolls } = recorder(seed);
    const tape = [];
    const rec = (name, args, answer) => {
      tape.push([name, args, answer === undefined ? null : answer]);
      return answer;
    };
    const far = run % 2 ? 1.2e6 : 0;
    const cove = (run + part) % 3 === 0;
    let settings = { rate: [0.7, 1.4, 0][run % 3], maxLive: 6 + run * 4, clusterRate: [0.1, 0.4, 0.8][part], maxClusters: 2, cove, waterDepth: 200 };
    let heavy = true, context = true, pos = [far + 10, -20, far - 30], heading = [0, 0, 1];
    const entries = new Map();
    const entryOf = (x, z) => `${Math.floor(x / 819.2)},${Math.floor(z / 819.2)}`;
    const objs = new Map();
    let nextId = 0;
    const obj = (pos) => {
      const id = ++nextId;
      const o = { id, p: [...pos], gone: false };
      objs.set(id, o);
      return {
        id,
        destroyed: () => rec('destroyed', [id], o.gone),
        position: () => rec('position', [id], o.p),
        destroy: () => { rec('destroy', [id]); o.gone = true; },
        add: (item) => rec('add', [id, item]),
      };
    };
    const loot = createUnderwaterLoot({
      settings: () => rec('settings', [], { ...settings }),
      canRunHeavy: () => rec('canRunHeavy', [], heavy),
      exteriorWaterContext: () => rec('exteriorWaterContext', [], context),
      playerPosition: () => rec('playerPosition', [], pos ? [...pos] : null),
      column: (x, z) => {
        const depth = 60 + 50 * Math.sin((x - far) * 0.011) + 40 * Math.cos((z - far) * 0.017) + (run === 3 ? -70 : 0);
        const ans = depth < 0.5 ? null : { depth, oceanY: 0, renderedSeafloorY: -depth + 0.3 * Math.sin(x), entry: (x + z) % 97 > 90 ? null : entryOf(x, z) };
        return rec('column', [x, z], ans);
      },
      hasNearbyColumn: (...a) => rec('hasNearbyColumn', a, world() < 0.9),
      inOrAboveDeepWater: (d) => rec('inOrAboveDeepWater', [d], world() < 0.8),
      view: () => {
        const v = world() < 0.15 ? null : { forward: world() < 0.1 ? [0, 1, 0] : heading, revealDistance: 30 + 20 * world() };
        rec('view', [], v);
        return v && { ...v, viewport: (p) => rec('viewport', [p], [(p[0] - pos[0]) * 0.013 + 0.5, (p[1] - pos[1]) * 0.02 + 0.5, (p[0] - pos[0]) * heading[0] + (p[2] - pos[2]) * heading[2]]) };
      },
      playerForward: () => rec('playerForward', [], world() < 0.2 ? null : heading),
      vision: () => rec('vision', [], 40 + 10 * world()),
      pixelOrigin: (e) => {
        const [a, b] = e.split(',').map(Number);
        return rec('pixelOrigin', [e], [a * 819.2, 3, b * 819.2]);
      },
      spawnContainer: ({ pos: p, record, entry }) => {
        rec('spawnContainer', [p, record, entry], null);
        if (world() < 0.05) return null;
        const o = obj(p);
        tape[tape.length - 1][2] = o.id;
        return o;
      },
      spawnRubble: (entry, placements) => {
        rec('spawnRubble', [entry, placements], null);
        const w = world();
        if (w < 0.05) return null;
        const a = w < 0.7 ? obj(placements[0].local) : null;
        const ans = { count: placements.length - (w < 0.2 ? 1 : 0), anchor: a ? a.id : null };
        tape[tape.length - 1][2] = ans;
        return { count: ans.count, anchor: a };
      },
      spawnGuards: (centre) => rec('spawnGuards', [centre], Math.floor(world() * 4)),
      makeItem: (kind) => rec('makeItem', [kind], world() < 0.1 ? null : kind),
      roll,
    });
    const frames = [];
    for (let f = 0; f < 90; f++) {
      const t = f * 0.7;
      const turn = Math.sin(f * 0.05 + run);
      heading = [Math.sin(turn), 0, Math.cos(turn)];
      if (pos) pos = [pos[0] + heading[0] * 9, pos[1], pos[2] + heading[2] * 9];
      if (f === 30 + run) heavy = false;
      if (f === 34 + run) heavy = true;
      if (f === 48) context = false;
      if (f === 50) context = true;
      if (f === 55 + run) pos = null;
      if (f === 57 + run) pos = [far + 500, -20, far + 500];
      if (f === 70) settings = { ...settings, cove: !settings.cove, maxLive: 3 };
      for (const o of objs.values()) if (!o.gone && world() < 0.02) o.gone = true; // a player picked it up
      if (f === 80) {
        tape.push(['reset', [], null]);
        loot.reset();
      } else {
        tape.push(['pump', [t], null]);
        loot.pump({ time: t });
      }
      frames.push(loot.debug);
    }
    add('run', [tape, rolls], frames);
  }
  total += write(`b_deep_loot_${part}.json`);
}
console.log(`b_deep_loot: ${total} cases`);
