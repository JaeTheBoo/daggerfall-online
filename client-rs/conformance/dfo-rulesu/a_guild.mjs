// The guild's own powers table as the client reads it (crates/dfo-rulesu guild_powers): guildLaw.js guildMay over a
// view's `powers` (the default table, a guild's own, odd rows), the master-only test guildShopPage.js guildWareWhy and
// guildLogoPage.js guildLogoNodes make of it, guildWareWhy whole, and the logo card's facts.
import { guildMay, guildPowersOf, GUILD_POWERS, GUILD_POWERS_EDITABLE } from '../../../src/net/guild/guildLaw.js';
import { HALL_POWERS } from '../../../src/net/hallLaw.js';
import { guildWareWhy } from '../../../src/ui/guild/guildShopPage.js';
import { rulesuCases } from './cases.mjs';

const { add, write } = rulesuCases();
const powers = [...new Set([...Object.keys(GUILD_POWERS), ...Object.keys(HALL_POWERS), 'nosuch'])];
const tables = [
  undefined,
  null,
  {},
  guildPowersOf(null, 4),
  guildPowersOf({ shop: [1, 2], logo: [3], decorate: [1] }, 6),
  { shop: [0], logo: [0, 2], decorate: [0, 1, 2, 3] },
  { shop: null, invite: [0, 5, 7] },
  { logo: [-0] },
];
const ranks = [0, 1, 2, 3, 5, 7, 8, -1, 1.5, NaN];
for (const t of tables)
  for (const p of powers) add('guildMay', [ranks, p, t ?? null, t === undefined], ranks.map((r) => guildMay(r, p, t)));

const master = (v, p) => JSON.stringify(v?.powers?.[p] ?? [0]) === '[0]';
const views = [null, {}, { powers: null }, { powers: {} }, ...tables.filter(Boolean).map((t) => ({ powers: t }))];
for (const v of views) for (const p of ['shop', 'logo']) add('masterOnly', [v, p], master(v, p));

const shops = [
  null,
  { open: false },
  { open: true, marks: 100, guildMarks: 500, buysForGuild: true },
  { open: 1, marks: 5, guildMarks: 5, buysForGuild: false },
  { open: true, marks: '250', guildMarks: 40, buysForGuild: 0 },
  { open: true, marks: null, guildMarks: 1000, buysForGuild: true },
];
const wares = [
  { key: 'guildcrest', kind: 'crest', payer: 'account', price: 100, held: false },
  { key: 'guildcrest', kind: 'crest', payer: 'account', price: 100, held: true },
  { key: 'insigniaarmlet', kind: 'armlet', payer: 'account', price: 250, held: 0 },
  { key: 'brazier', kind: 'furniture', payer: 'guild', price: 40, owned: 1, max: 2, placed: 0 },
  { key: 'banner', kind: 'furniture', payer: 'guild', price: 600, owned: 0, max: 4, placed: 0 },
  { key: 'throne', kind: 'furniture', payer: 'guild', price: 10, owned: 3, max: 3, placed: 3 },
];
const shopViews = [null, { powers: { shop: [0] } }, { powers: { shop: [0, 2] } }];
for (const s of shops) for (const w of wares) for (const v of shopViews) add('guildWareWhy', [s, w, v], guildWareWhy(s, w, v));

const logos = [
  { rank: 0, logo: 'abc', logoReview: null, powers: null },
  { rank: 2, logo: null, logoReview: true, powers: { logo: [0, 2] } },
  { rank: 2, logo: '', logoReview: 0, powers: { logo: [0] } },
  { rank: 1, logo: null, powers: { logo: [0, 3] } },
  { rank: 3, logo: 'x', logoReview: 'y', powers: { logo: [0, 3] } },
  { logo: null },
];
for (const v of logos) add('logoFacts', [v], [!!v.logo, !!v.logoReview, guildMay(v.rank, 'logo', v.powers), master(v, 'logo')]);

// seatHallHost.js `here`: a palace hall's keeper - its member, and `decorate` in the guild's own table
const mines = [null, { rank: 0 }, { rank: 2 }, { rank: 2, powers: { decorate: [0, 2] } }, { rank: '1', powers: null }];
for (const m of mines)
  for (const member of [true, false])
    add('seatKeeper', [member, m], member && guildMay(Number(m?.rank), 'decorate', m?.powers ?? null));
add('editable', [], [...GUILD_POWERS_EDITABLE]);
console.log(`dfo-rulesu a_guild: ${write('a_guild.json')} cases`);
