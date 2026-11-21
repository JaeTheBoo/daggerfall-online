// src/scenes/caravanHost.js createCaravanHost `offers` and its `nextStop` against the Rust (crates/dfo-rulesl caravan):
// fixtures/dfo-rulesl/d_caravan.json. The real host is driven over a made-up trip on a straight way; each case writes
// the law's answers the door reads (caravanDoor.js keepsCounter, escortOffer, escortPay - dfo-society's, proven there),
// the host's state (the contract, the robbery, online, a journey free), and the rows the door opened; pressing the travel
// row writes the minute the journey goes to (nextStop).
const src = '../../../src/';
const { createCaravanHost } = await import(`${src}scenes/caravanHost.js`);
const { keepsCounter, escortOffer, escortPay } = await import(`${src}systems/livingWorld/caravanDoor.js`);
const { ruleslCases, mulberry32 } = await import('./cases.mjs');

const { add, write } = ruleslCases();
const rng = mulberry32(64);
const pick = (a) => a[Math.floor(rng() * a.length)];

for (let k = 0; k < 500; k++) {
  const len = 2000 + Math.floor(rng() * 200000);
  const t0 = 1440 * (10 + Math.floor(rng() * 50)) + Math.floor(rng() * 1440);
  const pace = pick([20, 33.5, 60]);
  const walk = len / pace;
  const leader = { id: 'r1', name: pick(['Ann Lee', 'Bo', 'Cass Moor']), cls: null };
  const trip = {
    id: `trip${k}`,
    kind: pick(['merchant', 'merchant', 'pedlar', 'carter', 'hunter']),
    leader,
    party: [leader, { id: 'r2', name: 'Guard', cls: 3 }],
    from: { blocks: Math.floor(rng() * 40) },
    to: { mapId: 1234 },
    way: { pts: [[0, 0], [len, 0]], cum: [0, len], len },
    pace,
    trim0: 0,
    trim1: 0,
    outT0: t0,
    outT1: t0 + walk,
    backT0: t0 + walk + 600,
    backT1: t0 + 2 * walk + 600,
    fallen: rng() < 0.2 ? [{ res: leader, t: t0 + walk / 2 }] : [],
    enc: rng() < 0.4 ? { t0: t0 + walk * pick([-0.1, 0.3, 0.9, 1.2]) } : null,
    sea: rng() < 0.1 ? {} : null,
    turned: false,
  };
  const t = t0 + pick([-2000, -500, 0, 1, 60, 400]) + Math.floor(rng() * walk * 1.2);
  const level = pick([1, 7, 30, 2.5]);
  const contract = pick([null, null, { trip: trip.id, t: t - 10, near: t - 5 }, { trip: 'other' }]);
  const robbed = rng() < 0.2 ? t - 30 : null;
  const online = rng() < 0.3;
  const door = rng() < 0.85;
  const free = rng() < 0.7;
  let rows = null;
  let until = null;
  const res = { id: rng() < 0.9 ? 'r1' : 'r2', name: leader.name };
  const host = createCaravanHost({
    relations: () => ({
      escort: () => contract,
      setEscort: () => {},
      wares: () => (robbed != null ? { robbed } : null),
    }),
    clock: () => t,
    findTrip: () => trip,
    level: () => level,
    online: () => online,
    travelWith: door ? (_trip, u) => ((until = u), false) : undefined,
    travelFree: () => free,
    choose: (_lines, options) => {
      rows = options.map((o) => o.label);
      options.find((o) => o.code === 'KeyR')?.action();
    },
  });
  const opened = host.offers({ living: { res } }, () => {});
  add(
    'offers',
    [
      {
        leads: res.id === leader.id,
        keeps: keepsCounter(trip, res, t),
        robbed: robbed != null,
        contract: contract?.trip ?? null,
        trip: trip.id,
        offer: escortOffer(trip, t),
        pay: escortPay(trip, level, 0, t),
        online,
        door,
        free,
        t,
        outT1: trip.outT1,
        enc: trip.enc?.t0 ?? null,
      },
    ],
    { opened, rows, until },
  );
}
console.log(`d_caravan: ${write('d_caravan.json')} cases`);
