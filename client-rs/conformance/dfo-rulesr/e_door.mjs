// worldModes.js activateStaticDoor (a closure inside createWorldModes, which cannot run here) against the Rust
// (crates/dfo-rulesr static_door): its text is taken from the file and run over the names it reads. The laws it calls
// are the real ones (the home's door and prompt, the votes, the hall's gates, the lock's value and look, the greeting);
// the host's answers (the duel, the building, the home as last heard, the mode, the hours, the Open spell's roll, the
// bash's roll, the settings, the town's texts) are the case's, and every host call is written down in order. The
// towns are keyed past the Bay as well as in it. doorBash's page arm runs against the Rust's door_bash on a seeded die.
import { readFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';

const here = dirname(fileURLToPath(import.meta.url));
const src = '../../../src/';
const H = await import(`${src}systems/online/onlineHomes.js`);
const { HOME_VOTE_GONE_LINE } = await import(`${src}net/homeVoteLaw.js`);
const { homeMayEnter } = await import(`${src}net/homeLaw.js`);
const { DOOR_SPELL_TEXT } = await import(`${src}systems/mysticism.js`);
const { DOOR_TYPE } = await import(`${src}world/meshReader.js`);
const { BUILDING_TYPES } = await import(`${src}world/buildingNames.js`);
const { buildingLockValue, lockedExteriorDoorText } = await import(`${src}systems/buildingLocks.js`);
const { lookAtLockText } = await import(`${src}world/actionSystem.js`);
const { buildingGreeting, shopQualityPresentation } = await import(`${src}systems/buildingGreeting.js`);
const { isShop } = await import(`${src}systems/shopStock.js`);
const { decorListKey } = await import(`${src}scenes/decor/decorRoom.js`);
const { doorBash } = await import(`${src}scenes/doorBash.js`);
const { DEED_LOCK_MOST } = await import(`${src}net/gsBashLaw.js`);
const { CRIMES } = await import(`${src}systems/crimes.js`);
const { rulesrCases, mulberry32 } = await import('./cases.mjs');

const text = readFileSync(join(here, '../../../src/scenes/worldModes.js'), 'utf8');
const from = text.indexOf('  async function activateStaticDoor(');
const to = text.indexOf('\n  /** INSTANCES (the audit', from);
if (from < 0 || to < 0) throw new Error('worldModes.js activateStaticDoor is gone');
// eslint-disable-next-line no-new-func
const make = new Function('S', `with (S) { return (${text.slice(from, to).trim()}); }`);

let c = null, log = null;
const say = (t, d) => log.push(['Say', t, d ?? null]);
const scope = {
  audio: { playOneShot: () => log.push(['BashSound']) },
  SOUND: { PlayerDoorBash: 1 },
  DOOR_TYPE,
  get host() {
    return {
      duelHolds: () => c.duel,
      onlineHomes: c.online ? { waitFor: async (t) => log.push(['WaitHomes', t]) } : null,
      seatHall: { here: () => c.seatHall },
      homeDecor: c.decor ? { list: () => [] } : null,
      spawnCityGuards: () => {},
    };
  },
  setMidScreenText: (t) => log.push(['MidText', t]),
  DUEL_DOOR_TEXT: 'You cannot leave the ring while you duel.',
  enterDungeonDoor: () => 'Dungeon',
  enterBuildingDoor: () => 'Building',
  buildingDataForDoor: () => c.bd,
  discoveryLocationId: () => c.disc,
  discoverBuilding: (l) => log.push(['Discover', l]),
  questBuildingSource: null,
  homeCandidate: H.homeCandidate,
  homeTownOf: (b) => b?.townMapId || (c.mapId ?? 0),
  homeOf: () => c.home,
  homeDoorFor: (b, home) => H.homeDoorAnswer(home, { partyNames: [], questSite: c.quest }),
  getInteractionMode: () => c.mode,
  openHomeRent: async () => log.push(['OpenHomeRent']),
  answerHomeTransfer: (_t, _k, _h, take) => log.push(['AnswerTransfer', take]),
  accountRefusalText: null,
  homeWallet: () => null,
  get townTalk() {
    return {
      say,
      showOverlay: (w) => log.push(['Overlay', w.lines]),
      randomText: () => c.random,
      lines: () => c.lines.map((t) => ({ text: t })),
    };
  },
  isHomeVoteVerb: H.isHomeVoteVerb,
  homeVotePressable: H.homeVotePressable,
  homeVoteOfVerb: H.homeVoteOfVerb,
  pressHomeVote: (_b, v) => log.push(['PressVote', v]),
  HOME_VOTE_GONE_LINE,
  pressHomeMute: (verb, town, home) => (log.push(['Mute', verb, town, home !== null]), c.mute),
  homeVoteRows: H.homeVoteRows,
  openHomeVoteMenu: (_b, _h, _d, onward) => log.push(['OpenVoteMenu', onward !== null]),
  homeOnward: () => () => {},
  homeLockedLine: H.homeLockedLine,
  homeOfferPrice: () => c.price,
  pressHomeBuy: (_b, p) => log.push(['PressHomeBuy', p]),
  turnHomeEntry: () => log.push(['TurnHomeEntry']),
  openHomeSale: () => log.push(['OpenHomeSale']),
  openHomeTransfer: () => log.push(['OpenHomeTransfer']),
  HOME_VERB: H.HOME_VERB,
  HALL_VERB: H.HALL_VERB,
  pressHallBuy: (_b, p) => log.push(['PressHallBuy', p]),
  hallEntryTurnable: H.hallEntryTurnable,
  turnHallEntry: () => log.push(['TurnHallEntry']),
  hallSellable: H.hallSellable,
  openHallSale: () => log.push(['OpenHallSale']),
  homeDoorPrompt: H.homeDoorPrompt,
  get _homeDeclined() {
    return { has: (id) => (log.push(['Declined', id]), c.declined) };
  },
  homeIdOf: (bd) => `${bd?.townMapId || (c.mapId ?? 0)}:${bd?.buildingKey}`,
  hallManaged: H.hallManaged,
  openHomeOwnerMenu: () => log.push(['OpenOwnerMenu']),
  openHallMenu: () => log.push(['OpenHallMenu']),
  openHomeOffer: (_b, p) => log.push(['OpenOffer', p]),
  resolveBuildingUnlocked: () => c.unlocked,
  exteriorOpenSpellFor: () => (c.spell === null ? null : { holderLevel: c.spell }),
  get playerEntity() {
    return { level: c.level };
  },
  triggerExteriorOpen: (lock, lv) => (log.push(['RollOpen', lock, lv]), c.roll),
  consumeDoorSpell: () => log.push(['SpellSpent']),
  DOOR_SPELL_TEXT,
  buildingLockValue,
  skillValue: () => c.lockpick,
  SKILLS: { Lockpicking: 0 },
  lockedExteriorDoorText,
  lookAtLockText,
  lockHost: { frontDoor: ({ lock, skill, key }) => ({ end: 'Lockpick', lock, skill, key }) },
  doorBash: async ({ lock, opened, shop, mark }) => (log.push(['Bash', lock, opened, shop, mark]), c.bash),
  isShop,
  setCrimeCommitted: () => {},
  primeDecorList: (key) => log.push(['PrimeDecor', key]),
  BUILDING_TYPES,
  decorListKey,
  buildingGreeting,
  houseOwnedAt: () => c.owned,
  ChoiceWindow: class {
    constructor({ lines }) {
      this.lines = lines;
    }
  },
  shopQualityPresentation: () => c.shown,
  getInt: () => c.hudDelay,
  plaqueListing: () => false,
  worldPlaqueOn: () => false,
};
const activateStaticDoor = make(scope);

const { add, write } = rulesrCases();
const rng = mulberry32(1207);
const pick = (xs) => xs[Math.floor(rng() * xs.length)];
const chance = (p) => rng() < p;
const VERBS = [null, null, null, null, ...Object.values(H.HOME_VERB), ...Object.values(H.HALL_VERB),
  ...Object.values(H.HOME_VOTE_VERB), 'home-mute', 'other'];
const TYPES = [1, 1, 1, 17, 17, 18, 19, 20, 20, 21, 22, 0, 2, 3, 8, 9, 12, 13, 14, 15, 16, 16, 11, 24];
// Towns in the Bay and past it (worldPixelKey's ids past 999 x 499 are as large as these)
const TOWNS = [0, 1, 42, 1234, 500017, 2_000_123, 7_340_211];

const homeOf = () => {
  if (chance(0.25)) return null;
  const h = { owner: pick(['Someone', 'An Owner']), entry: pick(['private', 'public', 'party', 'guild']) };
  if (chance(0.3)) h.own = true;
  if (chance(0.2)) h.rent = { rooms: 2 };
  if (chance(0.2)) h.offer = { from: 'x' };
  if (chance(0.2)) h.mine = true;
  if (chance(0.15)) h.deed = true;
  if (chance(0.3)) h.myVote = pick([1, -1, 0, 2]);
  if (chance(0.3)) {
    h.hall = { name: pick(['The Mages Guild', 'A Hall']) };
    if (chance(0.5)) h.member = true;
    if (chance(0.3)) h.insider = true;
    if (chance(0.4)) h.hallEntry = 'members';
    if (chance(0.4)) h.hallSell = true;
  }
  return h;
};

for (let k = 0; k < 1000; k++) {
  const bd = chance(0.08) ? null : {
    buildingType: chance(0.05) ? null : pick(TYPES),
    quality: chance(0.05) ? undefined : Math.floor(rng() * 21),
    factionId: pick([0, 0, 0, 1, 42, 108, 210]),
    buildingKey: chance(0.1) ? pick([0, -3, 1.5, 1 << 25]) : 1 + Math.floor(rng() * 6000),
  };
  if (bd && chance(0.5)) bd.townMapId = pick(TOWNS);
  if (bd && chance(0.4)) bd.townBook = pick([0, 5, 1234, 2_000_123]);
  const home = homeOf();
  c = {
    door: chance(0.85) ? 1 : pick([2, 3, 4]),
    record: chance(0.93),
    isBash: chance(0.2),
    homeAsked: chance(0.15),
    verb: pick(VERBS),
    listed: chance(0.3),
    picked: chance(0.3),
    duel: chance(0.05),
    bd,
    disc: chance(0.3) ? null : pick([0, 7, 99, 1_500_002]),
    mapId: pick(TOWNS),
    online: chance(0.85),
    home,
    may: home ? homeMayEnter(home, { partyNames: [] }) : true,
    quest: chance(0.15),
    mode: pick(['info', 'steal', 'talk', 'grab', 'info']),
    declined: chance(0.3),
    price: pick([0, 0, 5000, 12300]),
    mute: chance(0.1),
    unlocked: chance(0.5),
    spell: chance(0.3) ? 1 + Math.floor(rng() * 30) : null,
    roll: { opened: chance(0.5), alert: pick([null, 'readyToOpen', 'openFailed', 'spellEffectFailed']) },
    lockpick: Math.floor(rng() * 101),
    level: 1 + Math.floor(rng() * 40),
    bash: chance(0.5),
    owned: chance(0.2),
    seatHall: chance(0.5),
    decor: chance(0.6),
    shown: pick(['popup', 'hud', 'none']),
    random: pick(['Welcome.', '  ', 'Get out!', '']),
    lines: chance(0.3) ? [] : [pick(['The shop is fine.', ' ', 'Good wares']), pick(['Line two', ''])],
    hudDelay: 1 + Math.floor(rng() * 10),
  };
  log = [];
  const hit = { door: { doorType: c.door }, recordIndex: c.record ? 3 : undefined };
  const end = await activateStaticDoor(hit, [], c.isBash, { homeAsked: c.homeAsked, verb: c.verb, listed: c.listed, picked: c.picked });
  // the host's asks (the mute, the declined set, the Open roll, the bash) apart from the steps the ladder takes
  const asks = new Set(['Mute', 'Declined', 'RollOpen', 'Bash']);
  add('door', [c], { steps: log.filter((s) => !asks.has(s[0])), calls: log.filter((s) => asks.has(s[0])), end });
}

// doorBash's page arm (no server holds the law here): the die seeded, the crime it noticed
for (let k = 0; k < 300; k++) {
  const lock = Math.floor(rng() * 12), opened = chance(0.3), shop = chance(0.4), seed = 1 + k;
  const die = mulberry32(seed);
  let crime = 0;
  const open = await doorBash({ lock, opened, shop, mark: 'x', noticed: (cr) => (crime = cr), rand: die });
  add('bash', [lock, opened, shop, seed, shopQualityPresentation()], { open, crime });
}
for (const lock of [-3, 0, 0.5, 4.9, 12, 99, 1e9, NaN, -0.4]) add('servedLock', [lock, DEED_LOCK_MOST], Math.max(0, Math.min(DEED_LOCK_MOST, Math.trunc(lock) || 0)));
add('crimes', [], [CRIMES.Attempted_Breaking_And_Entering, CRIMES.Breaking_And_Entering]);
console.log(`e_door: ${write('e_door.json')} cases`);
