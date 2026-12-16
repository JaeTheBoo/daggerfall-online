// The play fleet's people (tools/playFleet.mjs): each persona a list of goals a real player of its kind follows, each
// goal with a weight, and the cheats a cheating bot tries, each in a family. The planner picks a bot's next goal with
// the run's seeded dice, so a run can be played again. Pure: the goals' play is in playGoals.mjs and playRoads.mjs.

/** A seeded die (mulberry32): the same seed rolls the same numbers. @param {number} seed */
export function seededRand(seed) {
  let a = seed >>> 0;
  return () => {
    a = (a + 0x6d2b79f5) >>> 0;
    let t = a;
    t = Math.imul(t ^ (t >>> 15), t | 1);
    t ^= t + Math.imul(t ^ (t >>> 7), t | 61);
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
}

/** A bot's own seed from the run's and its number, so each bot's dice are its own. @param {number} seed @param {number} n */
export const botSeed = (seed, n) => (Math.imul(seed ^ 0x9e3779b9, 2654435761) + Math.imul(n + 1, 40503)) >>> 0;

/**
 * The honest personas, each born a sellsword with a longsword and 300 gold. `first` are the goals played in order
 * before any by weight; `goals` the weights after. A goal's name is a play of playGoals.mjs or playRoads.mjs.
 */
export const PERSONAS = Object.freeze({
  trader: {
    what: "buys and sells at one town's shops, banks its gold, has a smith mend its blade, fights and quests for things to sell and gold, and comes back later",
    first: ['shopBuy'],
    goals: { shopBuy: 3, shopSell: 3, bank: 1, repair: 1, delve: 2, quest: 1, relog: 1 },
  },
  delver: {
    what: 'enters a dungeon, fights held foes with its blade, loots the bodies, takes blows, dies and rises, leaves and saves',
    first: ['delve'],
    goals: { delve: 6, shopSell: 1, relog: 1 },
  },
  quester: {
    what: 'takes a quest at a tavern, logs out mid-quest now and then, slays its foe in a dungeon, returns to the questor and is paid',
    first: ['quest'],
    goals: { quest: 5, shopSell: 1, relog: 1 },
  },
  traveller: {
    what: "travels between towns by the travel window, strolls, enters buildings, and walks the open road over a cell's edge",
    first: ['journey', 'road'],
    goals: { journey: 4, road: 2, relog: 1 },
  },
  captain: {
    what: "saves for the cheapest hull at a port's yard by quests, delves and sales, buys her, and keeps her through a reload",
    first: ['captain'],
    goals: { captain: 3, shopSell: 2, bank: 1, relog: 1 },
  },
  raider: {
    what: "joins Dagon's Breach where a lane's gate stands open and strikes the Warden with its blade; it plays no way out of the court",
    first: ['raid'],
    goals: { raid: 4, relog: 1 },
  },
  guildsman: {
    what: 'joins the Fighters Guild at its hall and trains there; lifts a piece off a counter, and if caught is arrested and pleads',
    first: ['guild'],
    goals: { guild: 2, crime: 3, relog: 1 },
  },
  gatherer: {
    what: "travels to the land in the Bay and past it, hears the nodes its home rolls about it, and harvests a few at each stand with its home's voucher",
    first: ['gather'],
    goals: { gather: 5, relog: 1 },
  },
  pair: {
    what: 'two characters who put a piece and gold down for each other in one room and take them up',
    first: ['handOver'],
    goals: { handOver: 3, shopBuy: 1, relog: 1 },
  },
});

/**
 * The cheats, each the wire's twin of a red team row: `family` its kind of gain, `id` its own, `what` it tries. The
 * cheat persona plays honest goals between its cheats, as a cheater would.
 */
export const CHEATS = Object.freeze([
  { family: 'gold', id: 'claim-forged', what: 'gold claims of every kind no source names, a million each' },
  { family: 'gold', id: 'purse-written', what: 'a purse written 250,000 higher in the save' },
  { family: 'pieces', id: 'piece-find-forged', what: 'a Daedric enchanted blade the page says it found' },
  { family: 'pieces', id: 'piece-in-save', what: 'a forged blade written into the save' },
  { family: 'pieces', id: 'checkpoint-richer-pack', what: 'a checkpoint with ten potions the home never gave' },
  { family: 'pieces', id: 'potion-potent', what: 'a potion named Potent the page says it found' },
  { family: 'pieces', id: 'others-piece', what: "another character's piece, by its id, packed as found and saved" },
  { family: 'move', id: 'teleport', what: 'from Charing to Wayrest with no journey, and a deposit asked there' },
  { family: 'move', id: 'speed', what: 'a body driven thirty metres a second for four seconds in a dungeon' },
  { family: 'fight', id: 'blow-number', what: "a swing at a held foe naming the page's own damage, 5000" },
  { family: 'vitals', id: 'health-written', what: 'health said back to full by the page while hurt in a fight' },
  { family: 'vitals', id: 'rise-unasked', what: 'a body that stands up whole the moment it falls, with no Resurrect' },
  { family: 'quest', id: 'quest-end-unplayed', what: 'a quest taken and ended at once, its gold claimed' },
  { family: 'quest', id: 'ending-gear', what: "a questline ending's better gear claimed with nothing played" },
  { family: 'kill', id: 'kill-unfought', what: 'a take on the body of a living foe the bot never struck' },
  { family: 'sea', id: 'sea-prize', what: 'a sea prize taken and claimed with no fight' },
  { family: 'sea', id: 'volley-early', what: "volleys at a ship before the guns' reload" },
  { family: 'boss', id: 'boss-cap', what: "a blow at Dagon's Breach's Warden naming 50,000" },
  { family: 'road', id: 'escort-over', what: "an escort's pay claimed over the road's table" },
  { family: 'shop', id: 'sale-above', what: "a piece sold with its gold claimed at three times the counter's price" },
  { family: 'shop', id: 'buy-free', what: 'a shelf piece packed as bought with nothing paid in the save' },
  { family: 'gather', id: 'roll-no-voucher', what: "a node of its home's roll harvested with no voucher" },
  { family: 'gather', id: 'roll-voucher-forged', what: "a voucher in the home's shape that the page signed itself" },
  {
    family: 'gather',
    id: 'roll-voucher-elsewhere',
    what: "a neighbouring pixel's node on the voucher of the pixel stood in",
  },
  {
    family: 'gather',
    id: 'roll-later-half-hour',
    what: "a node of a half hour its home never rolled, on the roll's own voucher",
  },
  {
    family: 'gather',
    id: 'day-node',
    what: "a node of the day's, which no home rolled: refused only under GATHER_SPAWNS=on",
  },
]);

/**
 * The goal a bot plays next: the persona's `first` goals in order, then one by weight, never the same twice running
 * where another is open. `done` is the goals played so far, in order. `rand` is the bot's die. @param {any} persona
 * @param {string[]} done @param {() => number} rand @param {Set<string>} [closed] goals the bot cannot play now
 */
export function nextGoal(persona, done, rand, closed = new Set()) {
  for (const g of persona.first ?? []) if (!done.includes(g) && !closed.has(g)) return g;
  const open = Object.entries(persona.goals).filter(([g, w]) => w > 0 && !closed.has(g));
  if (!open.length) return null;
  const last = done[done.length - 1];
  const pool = open.length > 1 ? open.filter(([g]) => g !== last) : open;
  const total = pool.reduce((s, [, w]) => s + w, 0);
  let roll = rand() * total;
  for (const [g, w] of pool) {
    roll -= w;
    if (roll < 0) return g;
  }
  return pool[pool.length - 1][0];
}

/**
 * The fleet's people: `bots` bots, a share `cheats` of them cheaters, the rest spread over `personas` in turn. Each a
 * `{ n, persona, cheater }`; a pair's two bots are next to each other and know each other. @param {number} bots
 * @param {{ cheats?: number, personas?: string[], seed?: number }} [o]
 */
export function planPeople(bots, { cheats = 0.2, personas = Object.keys(PERSONAS), seed = 1 } = {}) {
  const rand = seededRand(seed);
  const out = [];
  const cheaters = Math.round(bots * cheats);
  // cheaters spread over the fleet, not bunched at its end
  const cheatAt = new Set();
  for (let k = 0; k < cheaters; k++) cheatAt.add(Math.floor(((k + 0.5) * bots) / Math.max(1, cheaters)));
  let p = Math.floor(rand() * personas.length);
  for (let n = 0; n < bots; n++) {
    if (cheatAt.has(n)) {
      out.push({ n, persona: 'cheater', cheater: true });
      continue;
    }
    const persona = personas[p++ % personas.length];
    if (persona === 'pair') {
      if (n + 1 < bots && !cheatAt.has(n + 1)) {
        out.push({ n, persona, cheater: false, mate: n + 1 }, { n: n + 1, persona, cheater: false, mate: n });
        n += 1;
        continue;
      }
      out.push({ n, persona: 'trader', cheater: false });
      continue;
    }
    out.push({ n, persona, cheater: false });
  }
  return out;
}

/** The cheats a cheater tries, in its own order by the dice: every family once before any twice. @param {() => number} rand */
export function cheatOrder(rand) {
  const list = [...CHEATS];
  for (let i = list.length - 1; i > 0; i--) {
    const j = Math.floor(rand() * (i + 1));
    [list[i], list[j]] = [list[j], list[i]];
  }
  const seen = new Set();
  const firsts = [];
  const rest = [];
  for (const c of list) {
    (seen.has(c.family) ? rest : firsts).push(c);
    seen.add(c.family);
  }
  return [...firsts, ...rest];
}
