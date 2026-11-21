// What the Folios offer, against the Rust (crates/dfo-rulesn pass_folio): the real passItemState, passUnlockState,
// passShownSeason and passItemsIn over random flows - reading, out, a guest, the Folios or Aurum shut, no card or another
// season's, the Gilded Folio unlocked or not, items bought (a page's worth, or odd entries), a balance rich, poor, in
// debt or not a number - at moments before the folios open, on their day, in the season and long after.
const src = '../../../src/';
const P = await import(`${src}ui/enhanced/enhancedPass.js`);
const L = await import(`${src}net/battlePassLaw.js`);
const { rulesnCases, mulberry32 } = await import('./cases.mjs');

const { add, write } = rulesnCases();
const rng = mulberry32(8809);
const pick = (xs) => xs[Math.floor(rng() * xs.length)];
const s1 = L.passSeasonById('s1');
const NOWS = [s1.tracksFromMs - 1, s1.tracksFromMs, s1.fromMs + 5 * 864e5, s1.toMs + 864e5, 0, NaN];
const grants = P.passItemsIn('s1').map((it) => it.grant);

add('items', ['s1'], P.passItemsIn('s1'));
add('items', ['s9'], P.passItemsIn('s9'));
for (let k = 0; k < 300; k++) {
  const good = rng() < 0.7;
  const stage = good ? 'in' : pick(['in', 'in', 'loading', 'out']);
  const flow = !good && rng() < 0.1 ? null : { stage };
  if (flow) {
    if (good || rng() < 0.8) flow.account = { handle: good ? 'someone' : pick(['someone', '']) };
    if (good || rng() < 0.8) {
      const bought = grants.filter(() => rng() < pick([0.1, 0.4, 0.8]));
      if (rng() < 0.1) bought.push(5, null, 'nope');
      flow.pass = { season: good ? 's1' : pick(['s1', 's2', 7]), open: good || rng() < 0.8, bought: rng() < 0.95 ? bought : 'x' };
      if (rng() < 0.9) flow.pass.tracks = { premium: pick([true, true, false, 1]) };
    }
    if (rng() < 0.95) flow.aurum = { open: good || rng() < 0.8, balance: pick([0, 50, 400, 1200, 5000, 99999, -300, '700', 'x', null]) };
  }
  const now = good ? pick([...NOWS.slice(1, 4), ...NOWS.slice(1, 4), ...NOWS]) : pick(NOWS);
  const season = good ? 's1' : pick(['s1', 's2']);
  const grant = rng() < 0.9 ? pick(grants) : 'title:none';
  add('item', [flow, season, grant, now], P.passItemState(flow, season, grant, now));
  add('unlock', [flow, season, now], P.passUnlockState(flow, season, now));
  if (k < 40) add('shown', [flow, now], P.passShownSeason(flow, now)?.id ?? null);
}
console.log(`dfo-rulesn i_pass_folio: ${write('i_pass_folio.json')} cases`);
