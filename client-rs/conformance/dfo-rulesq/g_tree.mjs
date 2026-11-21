// src/scenes/treeHost.js treeKind's fall - `felled` (the tree tips away from the player, its logs laid at its foot once
// their picture is in), `frame` (the fall's tip, gone once flat; the logs taken when walked over), `refused` (a fall
// taken back, its logs never laid) and `dropped` (a pixel torn down) - against the Rust (crates/dfo-rulesq tree_fall).
//
// The logs' picture comes when the script says (`tex`): a refusal may land while it is under way.
const src = '../../../src/';
const { treeKind } = await import(`${src}scenes/treeHost.js`);
const { rulesqCases, mulberry32 } = await import('./cases.mjs');

const { add, write } = rulesqCases();
for (let seed = 1; seed <= 80; seed++) {
  const rng = mulberry32(seed * 29 + 7);
  const pick = (a) => a[Math.floor(rng() * a.length)];
  const log = [];
  let made = 0;
  const pending = [];
  const renderer = {
    createBillboardBatch: (archive, record, size, centers) => ({ tag: `${archive}/${record}#${made++}`, at: centers[0] }),
    destroyBatch: (b) => log.push(['gone', b.tag]),
  };
  const kind = treeKind({
    book: {}, renderer, flatBatchAabb: null,
    getTexture: () => new Promise((res) => pending.push(res)),
    billboardSize: () => ({ w: 1, h: 2 }), uploadRecord: () => {},
  });
  const entries = [0, 1].map((e) => ({
    id: e,
    tr: [rng() * 100 - 50, 0, rng() * 100 - 50],
    batches: [],
    forest: { base: pick([504, 508, 510]), archive: 504, groups: new Map([[0, { batch: { archive: 504, record: 1 }, size: { w: 3, h: 9 }, centers: [[1, 0, 2], [5, 1, -3], [0, 0, 0]] }]]) },
  }));
  const ops = [];
  const out = [];
  const keys = ['tree:1:2:3:0', 'tree:1:2:3:1', 'tree:1:2:3:2'];
  for (let s = 0; s < 30; s++) {
    log.length = 0;
    const w = rng();
    if (w < 0.3) {
      const e = Math.floor(rng() * 2);
      const i = Math.floor(rng() * 4);   // a flat its wood no longer has: no fall
      const key = pick(keys);
      const from = rng() < 0.1 ? [entries[e].forest.groups.get(0).centers[i]?.[0] + entries[e].tr[0], 0, entries[e].forest.groups.get(0).centers[i]?.[2] + entries[e].tr[2]] : [rng() * 40 - 20, 1, rng() * 40 - 20];
      ops.push(['fell', e, i, key, from]);
      const before = entries[e].batches.length;
      kind.felled({ key, flat: { group: 0, i } }, { entry: entries[e], from, tr: entries[e].tr });
      const b = entries[e].batches.length > before ? entries[e].batches[entries[e].batches.length - 1] : null;
      out.push([b ? b.tip.slice() : null, log.slice()]);
    } else if (w < 0.45) {
      ops.push(['tex']);
      const res = pending.shift();
      if (res) { res({ recordCount: 40 }); for (let k = 0; k < 5; k++) await null; }
      const laid = entries.flatMap((e) => e.batches.filter((b) => b.tag.startsWith('504/31')).map((b) => [e.id, b.tag.split('#')[0], b.at]));
      out.push([!!res, laid, log.slice()]);
    } else if (w < 0.8) {
      const dt = pick([0.1, 0.5, 1.6, 0]);
      // now and then the feet stand by a tree's foot, where its logs lie
      const near = rng() < 0.4 ? pick([[1, 0, 2], [5, 1, -3], [0, 0, 0]]) : null;
      const feet = near
        ? [near[0] + rng() * 3 - 1.5 + entries[0].tr[0], 0, near[2] + rng() * 3 - 1.5 + entries[0].tr[2]]
        : [rng() * 40 - 20 + entries[0].tr[0], 0, rng() * 40 - 20 + entries[0].tr[2]];
      const gone = rng() < 0.1 ? 1 : -1;
      ops.push(['frame', dt, feet, gone]);
      const said = [];
      kind.frame(dt, { feet, translation: (en) => (en.id === gone ? null : en.tr), say: (x) => said.push(x) });
      const tips = entries.flatMap((e) => e.batches.filter((b) => b.tip).map((b) => [e.id, b.tip[2]]));
      out.push([tips, said, log.slice()]);
    } else if (w < 0.93) {
      const key = pick([...keys, 5]);
      ops.push(['refused', key]);
      kind.refused(key);
      out.push([log.slice()]);
    } else {
      const e = Math.floor(rng() * 2);
      ops.push(['dropped', e]);
      kind.dropped(entries[e]);
      out.push([log.slice()]);
    }
  }
  add('script', [entries.map((e) => [e.tr, e.forest.base]), ops], out);
}
console.log(`g_tree: ${write('g_tree.json')} cases`);
