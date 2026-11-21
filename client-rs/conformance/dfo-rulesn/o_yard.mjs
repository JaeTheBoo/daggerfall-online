// The shipmaster's window's pages, against the Rust (crates/dfo-rulesn yard_pages): the real createShipyardHost's
// model for the fleet, yard, refits and crew pages, over stub hosts - the Fleet's rows and where each ship lies, her
// hold, her hands and who of them is ashore, the shipwright's and the refits' models, the purse, the hall's day and
// the slots signed - each random. Every host read the page made is recorded, so the Rust is handed the same.
await import('../../../test/modsOff.js');
const { createShipyardHost } = await import('../../../src/scenes/shipyardHost.js');
const F = await import('../../../src/systems/fleet.js');
const { recruitsOf } = await import('../../../src/systems/crewHall.js');
const { rulesnCases, mulberry32 } = await import('./cases.mjs');

const { add, write } = rulesnCases();
const rng = mulberry32(8815);
const pick = (xs) => xs[Math.floor(rng() * xs.length)];
const int = (a, b) => a + Math.floor(rng() * (b - a + 1));
const WHERE = ['here', 'sailing', 'laidup', 'away', 'packed', 'here', 'laidup'];
const ROLES = ['Gunner', 'Boatswain', 'Navigator', 'Marine'];

let uidNext = 9000;
for (let c = 0; c < 150; c++) {
  F.restoreFleetSaveData({ v: 1, ships: [], crossed: [] });
  const n = int(0, 4);
  const ships = [];
  const packed = new Map();
  for (let i = 0; i < n; i++) {
    const uid = uidNext++;
    const hull = int(0, 4);
    const rec = F.knowShip(uid, hull, 0, pick([undefined, 500, 1e9, 30000]));
    const where = pick(WHERE);
    const hasBoat = where === 'here' || where === 'sailing' || rng() < 0.3;
    const hands = Array.from({ length: int(0, 5) }, (_, k) => ({
      name: `Hand ${k}`, role: pick(ROLES), fights: pick([0, 3, 2.7, undefined]), boardings: pick([1, undefined]),
      mobile: pick([134, 135, 140]), gender: int(0, 1), hall: rng() < 0.5 ? `${int(1, 9)}:${int(1, 30)}:${int(0, 5)}` : undefined,
    }));
    const boat = hasBoat ? { uid, Cargo: { Items: Array.from({ length: pick([0, 0, 2]) }) }, hands, away: new Set(hands.map((_, k) => k).filter(() => rng() < 0.2)) } : null;
    if (!hasBoat || rng() < 0.3) packed.set(String(uid), Array.from({ length: pick([0, 1]) }));
    const status = rng() < 0.15 ? null : {
      hull: pick([50, 100, 0]), maxHull: pick([100, 0]), inFight: rng() < 0.1, crew: pick([0, 6, 12, 30, 45]), maxCrew: pick([0, 20, 40, 60]),
    };
    const can = {};
    if (rng() < 0.3) can.yard = 'Not here.';
    if (rng() < 0.3) can.refit = 'No.';
    const row = { uid, label: `Ship ${uid}`, hullName: `Hull ${hull}`, hull, status, can, loan: rng() < 0.1 ? 500 : undefined };
    ships.push({ row, rec, where, boat, ashore: pick([0, 0, 1]), aboard: pick([0, 0, 2]), cabin: pick([0, 0, 3]) });
  }
  if (rng() < 0.2 && ships.length) F.crossFleetData({ Fleet: { ships: [{ uid: ships[0].row.uid }] } });
  const sea = rng() < 0.8, sailing = rng() < 0.8;
  const site = rng() < 0.1 ? null : { name: 'The Yard', keeper: { name: 'Keeper' }, crewName: rng() < 0.5 ? undefined : 'Hall', crewmaster: { name: 'Master' }, townName: 'Wayrest', mapId: pick([0, 1234, 77]), regionIndex: pick([-1, 17, 23, 1.5]) };
  const day = pick([0, 3, 41.7, '12', undefined]);
  const slots = new Set([0, 1, 2, 3, 4, 5].filter(() => rng() < 0.2));
  const wait = rng() < 0.1;
  const reads = { recruits: null };
  const naval = sea ? {
    crewHands: (boat) => boat.hands,
    awayOf: (boat) => boat.away,
    yardModelOf: (boat) => ({ yardOf: boat.uid }),
  } : null;
  const fleet = {
    model: () => ({ ships: ships.map((s) => s.row) }),
    whereIs: (rec) => {
      const s = ships.find((x) => x.rec === rec);
      return { where: s.where, boat: s.boat };
    },
    offer: (uid) => (uid % 3 ? { refitOf: uid } : null),
  };
  const deps = {
    fleet: () => fleet,
    naval: () => naval,
    csa: () => (sailing ? { state: { PackedCargoes: packed } } : null),
    gold: () => pick([0, 1000, 50000.7, -5, '300']),
    skills: () => ({ mercantile: int(0, 100), personality: int(0, 100) }),
    day: () => day,
    ashore: (uid) => ships.find((s) => s.row.uid === uid).ashore,
    passengersAboard: (boat) => ships.find((s) => s.boat === boat).aboard,
    cabinHolds: (uid) => ships.find((s) => s.row.uid === uid).cabin,
    signs: { live: () => false, taken: () => ({ slots, wait }) },
  };
  const host = createShipyardHost(deps);
  const page = pick(['fleet', 'yard', 'refits', 'crew', 'crew', 'ships', 'bogus']);
  if (page === 'ships' || page === 'bogus') continue;
  const view = { page, uid: rng() < 0.5 ? null : pick([...ships.map((s) => s.row.uid), 1]) };
  const purse = deps.gold();
  deps.gold = () => purse;
  const skills = deps.skills();
  deps.skills = () => skills;
  const model = host.model(site, view);
  // the host's reads, as the Rust is handed them
  const dayN = Math.floor(Number(day ?? 0) || 0);
  const serving = [];
  for (const s of ships) if ([2, 3, 4].includes(s.row.hull) && s.boat && naval) for (const h of s.boat.hands) if (h.hall) serving.push(h.hall);
  reads.recruits = recruitsOf({ mapId: site?.mapId ?? 0, day: dayN, regionIndex: site?.regionIndex ?? -1, serving: new Set(serving) });
  const at = ships.map((s) => ({
    row: s.row, rec: s.rec, where: s.where, boat: !!s.boat,
    hold: s.where === 'here' || s.where === 'sailing' ? (s.boat?.Cargo?.Items?.length ?? 0) : (sailing ? (packed.get(String(s.row.uid))?.length ?? 0) : 0),
    ashore: s.ashore, aboard: s.aboard, cabin: s.cabin, crossed: F.fleetCrossed(s.row.uid),
    hands: s.boat ? s.boat.hands : [], away: s.boat ? [...s.boat.away] : [],
    yard: s.boat && naval ? { yardOf: s.row.uid } : null, refit: s.row.uid % 3 ? { refitOf: s.row.uid } : null,
  }));
  add('model', [view, site, at, { gold: purse, skills, sailing, sea, recruits: page === 'crew' ? reads.recruits : [], slots: [...slots], wait }], model);
}
console.log(`dfo-rulesn o_yard: ${write('o_yard.json')} cases`);
