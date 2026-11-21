// sdHost.js createSdHost's hollowOf (the Hollow a record names, found once a slot over the world's scan) against the
// Rust (crates/dfo-rulesr hollow). A load hook hands the closure out of the host. Each case is a run of presses over
// one host: a record (or none), and the scan the world answers (none while it is made, else one of a few scans, the
// same scan object for the same id). The host's laws are fixed laws of their arguments, the same in the Rust: the
// cities of a region (none for a townless one), the site (some slots and scans find none; pixels past the Bay too), the
// templates' count and the location built. Every host call is written down in order.
const src = '../../../src/';
const { register } = await import('node:module');
const TAP = '  /** A record the hub said:';
const BUILD = 'sdHollowLocation(r, site, template,';
const hook = `export async function load(url, ctx, next) {
  const r = await next(url, ctx);
  if (!url.endsWith('/scenes/superDungeon/sdHost.js')) return r;
  const text = String(r.source);
  if (!text.includes(${JSON.stringify(TAP)}) || !text.includes(${JSON.stringify(BUILD)})) throw new Error('sdHost.js tap: no record line or build');
  return { ...r, source: text.replace(${JSON.stringify(TAP)}, 'globalThis.__hollowOf = hollowOf;\\n' + ${JSON.stringify(TAP)})
    .replace(${JSON.stringify(BUILD)}, 'globalThis.__locate(r, site, template,') };
}`;
register('data:text/javascript,' + encodeURIComponent(hook));
const { createSdHost } = await import(`${src}scenes/superDungeon/sdHost.js`);
const { rulesrCases, mulberry32 } = await import('./cases.mjs');

const { add, write } = rulesrCases();
console.warn = () => {};

/** The host's laws (e_hollow.rs's twins). */
const citiesOf = (r) =>
  r % 4 === 3 ? [] : Array.from({ length: 1 + (Math.abs(r) % 3) }, (_, i) => ({ name: `City ${r}.${i}`, region: r }));
const siteOf = (at, scanId, cities) => {
  if (!cities.length || (at.s + scanId) % 5 === 0) return null;
  const c = cities[(at.s + scanId) % cities.length];
  const px = ((at.s * 37 + scanId * 11) % 1400) - 100, py = ((at.s * 13 + scanId * 7) % 700) - 50;
  return { s: at.s, px, py, cityName: c.name, cityRegion: c.region, region: at.r };
};

// sdHollowLocation's stand-in (the hook calls it in its place): a location over the site and the template, none for
// some slots
let log = [];
globalThis.__locate = (r, site, template) => {
  log.push(['locate', r.s, r.r, template.i]);
  return r.s % 7 === 5 ? null : { name: `${site.cityName} hollow ${r.s}/${template.i}` };
};

const rng = mulberry32(5150);
const pick = (xs) => xs[Math.floor(rng() * xs.length)];
for (let k = 0; k < 160; k++) {
  const rescan = k % 2 === 1;
  const scans = [null, { id: 1 }, { id: 2 }, { id: 3 }];
  const tcount = pick([0, 1, 3, 5, 5]);
  log = [];
  let sc = null;
  createSdHost({
    now: () => 0,
    scan: () => (log.push(['scan']), sc),
    warmScan: () => log.push(['warm']),
    cities: (r) => (log.push(['cities', r]), citiesOf(r)),
    templates: () => (log.push(['templates']), Array.from({ length: tcount }, (_, i) => ({ i }))),
    where: (px, py) => ({ px, py }),
    findSite: (at, scan, cities) => (log.push(['site', at.s, at.r, scan.id, cities.length]), siteOf(at, scan.id, cities)),
    stand() {}, unstand() {}, inside: () => false, door: () => null, feet: () => null, sendFound: () => false, say() {},
    rescan,
  });
  const hollowOf = globalThis.__hollowOf;
  const presses = [], answers = [];
  const slots = [pick([1, 2, 7, 12, 40]), pick([3, 5, 9, 33])];
  const regions = [pick([0, 3, 5, 18, 7, 42, 61]), pick([-1, 11, 2, 15, 70])];
  for (let j = 0; j < 12; j++) {
    const which = rng() < 0.7 ? 0 : 1;
    const rec = rng() < 0.08 ? (rng() < 0.5 ? null : { s: 0, r: 1 }) : { s: slots[which], r: regions[which] };
    const scanId = rng() < 0.25 ? 0 : 1 + Math.floor(rng() * (rescan ? 3 : 1));
    sc = scans[scanId];
    presses.push([rec, scanId]);
    log.push(['press']);
    const h = hollowOf(rec);
    answers.push(h && { s: h.s, key: h.key, px: h.site.px, py: h.site.py, city: h.site.cityName, region: h.site.region, loc: h.loc.name });
  }
  add('hollow', [rescan, tcount, presses], { answers, log });
}
console.log(`f_hollow: ${write('f_hollow.json')} cases`);
