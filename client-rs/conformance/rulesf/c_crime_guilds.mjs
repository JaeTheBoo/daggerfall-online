// crimeGuilds.js against the Rust (crates/dfo-rulesf systems::crime_guilds): runs of thefts, murders and minute
// ticks on one player, the quest host starting, refusing, throwing or absent.
import * as G from '../../../src/systems/crimeGuilds.js';
import { rulesfCases, mulberry32 } from './cases.mjs';

const { add, write } = rulesfCases();
const rng = mulberry32(5150);
const warn = console.warn;
console.warn = () => {};

add('defaults', [], G.crimeGuildDefaults());
for (let i = 0; i < 60; i++) {
  const e = i % 3 === 0 ? {} : G.crimeGuildDefaults();
  if (i % 7 === 1) e.thievesGuildRequirementTally = G.INVITE_SENT;
  let now = Math.floor(rng() * 1e6);
  const steps = [];
  for (let k = 0; k < 40; k++) {
    now += Math.floor(rng() * 1500);
    const op = rng();
    if (op < 0.55) {
      const thieving = rng() < 0.5, amount = [1, 1, 5][Math.floor(rng() * 3)], clock = rng() < 0.1 ? null : now;
      const out = G.tallyCrimeGuildRequirements(e, thieving, amount, clock);
      steps.push(['tally', thieving, amount, clock, out, { ...e }]);
    } else {
      const host = ['start', 'refuse', 'throw', 'none'][Math.floor(rng() * 4)];
      const inside = rng() < 0.2, online = rng() < 0.4;
      G.setCrimeGuildQuestHost(host === 'none' ? null : { startQuest: () => { if (host === 'throw') throw new Error('no'); return host === 'start' ? {} : null; } });
      const out = G.handleStartingCrimeGuildQuests(e, { nowClassicMinutes: now, inside, online });
      steps.push(['handle', now, inside, online, host, out, { ...e }]);
    }
  }
  add('run', [{ ...(i % 3 === 0 ? {} : G.crimeGuildDefaults()), ...(i % 7 === 1 ? { thievesGuildRequirementTally: G.INVITE_SENT } : {}) }, steps.map((s) => s.slice(0, s[0] === 'tally' ? 4 : 5))], steps);
}
console.warn = warn;
console.log(`c_crime_guilds: ${write('c_crime_guilds.json')} cases`);
