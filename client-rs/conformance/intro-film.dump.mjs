// The intro film's built city and continent (src/ui/intro/introCity.js buildIntroCity, introTamriel.js
// buildTamrielField) and the constants its passes read, written raw for crates/dfo-ui-intro/examples/film.rs to draw.
// Output goes to the git-ignored fixtures/assets/intro-film/: it is big, and never committed.
// RUN (repo root): node client-rs/conformance/intro-film.dump.mjs
import { mkdirSync, writeFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { buildIntroCity } from '../../src/ui/intro/introCity.js';
import * as T from '../../src/ui/intro/introTamriel.js';
import { PICTURE_W, PICTURE_H } from '../../src/world/tamriel/tamrielFrame.js';

const out = join(dirname(fileURLToPath(import.meta.url)), 'fixtures', 'assets', 'intro-film');
mkdirSync(out, { recursive: true });
const put = (name, a) => writeFileSync(join(out, name), Buffer.from(a.buffer, a.byteOffset, a.byteLength));
const c = buildIntroCity();
const L = c.landmarks;
put('landmark-positions.f32', L.positions);
put('landmark-normals.f32', L.normals);
put('landmark-uvs.f32', L.uvs);
put('landmark-material.u8', L.material);
put('landmark-indices.u32', Uint32Array.from(L.indices));
put('buildings.f32', c.buildings);
put('trees.f32', c.trees);
put('ground.u8', Uint8Array.from(c.ground));
put('plan.u8', Uint8Array.from(c.plan));
const f = T.buildTamrielField();
put('field-rgba.u8', f.rgba);
put('field-border.u8', f.border);
writeFileSync(join(out, 'meta.json'), JSON.stringify({
  buildingCount: c.buildingCount,
  layout: c.layout,
  field: { w: f.w, h: f.h },
  farGround: T.fieldColourAt(f, T.IMPERIAL_CITY_AT[0] + 1.6, T.IMPERIAL_CITY_AT[1] + 1.6),
  picture: [PICTURE_W, PICTURE_H],
  unitM: T.UNIT_M, byteM: T.BYTE_M, shore: T.SHORE, ic: [...T.IMPERIAL_CITY_AT],
  rivers: T.RIVER_SEGMENTS.map((s) => [...s]),
  cities: T.CITY_POINTS.map((p) => [...p]),
  centre: T.tamrielCentre(), span: T.tamrielSpan(),
}));
console.log('wrote', out);
