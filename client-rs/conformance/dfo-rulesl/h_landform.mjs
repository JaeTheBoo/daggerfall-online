// src/world/landforms.js landformSitesBeyond against the Rust (crates/dfo-rulesl landform_beyond): fixtures/dfo-rulesl/
// h_landform.json. Made-up rows past the Bay, on it and at its edge, off the world's grid, a CUST block, cities and
// villages of every size, a row with no exterior; the table as [key, packed] in key order.
const src = '../../../src/';
const { landformSitesBeyond } = await import(`${src}world/landforms.js`);
const { ruleslCases, mulberry32 } = await import('./cases.mjs');

const { add, write } = ruleslCases();
const rng = mulberry32(68);
const pick = (a) => a[Math.floor(rng() * a.length)];

for (let k = 0; k < 60; k++) {
  const rows = [];
  for (let n = 0; n < 12; n++) {
    const px = pick([-3, -2, 1001, 1002, 1003, 500, -500, 3000, 8191, 8192, -8191, Math.floor(rng() * 4000) - 1000]);
    const py = pick([-3, 501, 502, 503, 250, 2000, -8192, Math.floor(rng() * 3000) - 1000]);
    const w = pick([1, 1, 2, 4, 8, 9]), h = pick([1, 2, 3, 8, 10]);
    const row = {
      px,
      py,
      loc:
        rng() < 0.1
          ? { exterior: null, mapTableData: { locationType: 0 } }
          : {
              exterior: { exteriorData: { width: w, height: h, blockNames: [pick(['CUSTAA00.RMB', 'TVRNAL01.RMB', 'CUST'])] } },
              mapTableData: rng() < 0.05 ? null : { locationType: pick([0, 1, 2, 5]) },
            },
    };
    rows.push(row);
  }
  const plain = rows.map((r) => ({
    px: r.px,
    py: r.py,
    exterior: !!r.loc?.exterior?.exteriorData && !!r.loc.mapTableData,
    width: r.loc?.exterior?.exteriorData?.width ?? 0,
    height: r.loc?.exterior?.exteriorData?.height ?? 0,
    first: r.loc?.exterior?.exteriorData?.blockNames[0] ?? '',
    city: r.loc?.mapTableData?.locationType === 0,
  }));
  add('beyond', [plain], [...landformSitesBeyond(rows)].sort((a, b) => a[0] - b[0]));
}
console.log(`h_landform: ${write('h_landform.json')} cases`);
