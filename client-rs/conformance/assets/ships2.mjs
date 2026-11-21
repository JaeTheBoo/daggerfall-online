// The large boat's and the carrack's still parts as the JS builds them on the mesh bench: largeBoatRig.js's stays,
// topmast, gaff spars, square yards and gaff topsail poses; carrackRig.js's yards and standing rigging; largeBoatModel.js's
// rudder, step, swivel and measured points. Each geometry as ships.mjs hashes it. Matched by crates/dfo-scene/tests/ships2.rs.
import './_worldpins.mjs';
import { fnv } from './_util.mjs';
import { geo } from './ships.mjs';

const lb = await import('../../../src/world/ships/largeBoatRig.js');
const cr = await import('../../../src/world/ships/carrackRig.js');
const lm = await import('../../../src/world/ships/largeBoatModel.js');
const gr = await import('../../../src/world/ships/galleonRig.js');
const kit = await import('../../../src/world/shipKit.js');
const art = await import('../../../src/world/ships/largeBoatArt.js');
const carArt = await import('../../../src/world/ships/carrackArt.js');
const f64 = (a) => fnv(Float64Array.from(a.flat(3)));

/** A module with some of its own functions exported too: a copy of it in the temp folder, its imports made absolute. */
async function opened(rel, names) {
  const { readFileSync, writeFileSync, mkdtempSync } = await import('node:fs');
  const { tmpdir } = await import('node:os');
  const { join } = await import('node:path');
  const url = new URL(`../../../src/${rel}`, import.meta.url);
  const src = readFileSync(url, 'utf8').replace(/from '(\.{1,2}\/[^']+)'/g, (_, p) => `from '${new URL(p, url).href}'`);
  const file = join(mkdtempSync(join(tmpdir(), 'ships2-')), rel.split('/').pop());
  writeFileSync(file, `${src}\nexport { ${names.join(', ')} };\n`);
  return import(file);
}
const lbo = await opened('world/ships/largeBoatRig.js', ['gaffSparsGeometry']);
const cro = await opened('world/ships/carrackRig.js', ['standingRiggingGeometry', 'shroudLines', 'ratlineLines']);
const lmo = await opened('world/ships/largeBoatModel.js', ['swivelGeometry']);

export default async function () {
  const R = lb.LARGE_BOAT_RIG;
  const stays = lb.stayLines();
  const plans = lb.PLANS.map((plan) => {
    const which = plan.sails.some((s) => s.stay === 'top') ? ['top'] : plan.top ? ['fore', 'top'] : ['fore'];
    const headY = plan.top ? R.topmast.topY - 0.1 : R.mast.topY - 0.12;
    const topsail = plan.sails.some((x) => x.kind === 'square' && x.yardY > R.mast.topY);
    return {
      stays: geo(lb.staysGeometry(which)),
      sails: plan.sails.map((s, k) => {
        const out = { key: lb.sailKey(lb.PLANS.indexOf(plan), s.name), kind: s.kind };
        if (s.kind === 'gaff') out.spars = geo(lbo.gaffSparsGeometry(s, topsail ? null : headY));
        if (s.kind === 'stay') out.corners = f64(Object.values(lb.staysailCorners(s)));
        if (s.kind === 'gaffTopsail') out.poses = ['port', 'starboard', 'center', 'stowed'].map((p) => f64(lb.gaffTopsailPose(s, p)));
        if (s.kind === 'square') {
          const d = (s.yardY > R.mast.topY ? R.topmast.footR + ((R.topmast.headR - R.topmast.footR) * (s.yardY - R.topmast.footY)) / (R.topmast.topY - R.topmast.footY) : R.mast.footR + ((R.mast.headR - R.mast.footR) * (s.yardY - R.mast.footY)) / (R.mast.topY - R.mast.footY)) + 0.17;
          const liftTo = [0, (s.yardY > R.mast.topY ? R.topmast.topY - 0.1 : R.mast.topY - 0.12) - s.yardY, 0];
          out.yard = geo(kit.inArchive(gr.yardGeometry(s.yardSpan, d, liftTo, { r: s.yardR, footropes: false }), art.LARGE_BOAT_ARCHIVE));
        }
        void k;
        return out;
      }),
      halyard: topsail ? null : headY,
    };
  });
  // gaffSparsGeometry is the module's own (not exported): its meshes are read off the rig the module builds
  const st = cr.SAILS.filter((s) => s.kind === 'square');
  return {
    largeBoat: {
      stays: f64([stays.fore.head, stays.fore.foot, stays.top.head, stays.top.foot, stays.bob.head, stays.bob.foot]),
      topmast: geo(lb.topmastGeometry()),
      plans,
      mastRadius: f64([0.9, 3, 6.3, 6.5, 9].map((y) => lb.MAST.radius(y))),
    },
    carrack: {
      yards: st.map((s) => {
        const d = s.mast === 'bowsprit' ? 0 : cr.CARRACK_RIG.footR + ((cr.CARRACK_RIG.headR - cr.CARRACK_RIG.footR) * (s.yardY - cr.CARRACK_RIG.footY)) / (cr.CARRACK_RIG.masts[s.mast].top - cr.CARRACK_RIG.footY) + 0.24;
        const lift = s.mast === 'bowsprit' ? [0, cr.bowspritUnderAt(s.z)[1] - s.yardY, 0] : [0, cr.CARRACK_RIG.masts[s.mast].top - 0.12 - s.yardY, 0];
        return { pivot: cr.boomPivot(s), yard: geo(kit.inArchive(gr.yardGeometry(s.yardSpan, d, lift), carArt.CARRACK_ARCHIVE)) };
      }),
      mizzenRadius: f64([2, 10, 19].map((y) => cr.MIZZEN.radius(y))),
      rigging: (() => { const g = cro.standingRiggingGeometry(); return { main: geo(g.mainShrouds), fore: geo(g.foreShrouds), stays: geo(g.stays), flagstaff: geo(g.flagstaff) }; })(),
      shrouds: f64(cro.shroudLines().map((l) => [l.head, l.foot, l.deadeye, l.plate])),
      rungs: cro.ratlineLines().length,
      under: f64([cr.bowspritUnder(0.3), cr.bowspritUnderAt(27)]),
    },
    model: {
      rake: lm.POST_RAKE_DEG,
      tillerEnd: lm.tillerEnd(),
      inverse: lm.toPostInverse([0.1, 2, -0.3]),
      helm: lm.HELM.stand,
      batteries: lm.LARGE_BOAT_BATTERIES,
      rudder: geo(lm.rudderGeometry()),
      step: geo(lm.helmStepGeometry()),
      swivel: geo(lmo.swivelGeometry()),
    },
  };
}
