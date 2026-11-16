// The ranks in the game: each tier's title and glyph in the token's vocabulary, held off the account row's tiers, drawn
// in the tier's colour, and the worn rank title painting its wearer's name (net/rankLaw.js, server-account/src/titles.js,
// ui/playerBadge.js).
import '../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { webcrypto } from 'node:crypto';
import { readFileSync } from 'node:fs';
import { MARKET_PRICE_MAX } from '../../src/net/marketLaw.js';
import { TITLES, GLYPHS, mintToken, verifyToken } from '../../src/net/identityToken.js';
import { RANK_TRACKS, RANK_TITLE_KEYS, RANK_GLYPH_KEYS, rankTiersOf, rankTitlesHeld, rankGlyphsHeld, rankTierOfTitle } from '../../src/net/rankLaw.js';
import { titlesHeld, glyphsOf } from '../../server-account/src/titles.js';
import { TITLE_TEXT, TITLE_RGBA, TITLE_GRADIENT, GLYPH_RGBA, GLYPH_PATH, GLYPH_MARK, GLYPH_DETAIL, GLYPH_STROKE, titleBadge, rankNamePaint, NAME_SHIMMER_CLASS, RANK_BRONZE } from '../../src/ui/playerBadge.js';
import { GLYPH_LABEL } from '../../src/ui/enhanced/enhancedAccount.js';
import { wardrobeEntry, sourceName } from '../../src/ui/collections/wardrobeCatalogue.js';
import { pdaRig } from '../pdaRig.mjs';
import { countSales, findTiers, RANK_TITLES } from '../../server-account/src/ranks.js';

const { subtle } = webcrypto;

test('RANKS IN THE GAME: each tier\'s title and glyph is a word of the vocabulary, last, in the law\'s order; a token carrying them verifies', async () => {
  assert.deepEqual(TITLES.slice(-6), [...RANK_TRACKS.activity.keys, ...RANK_TRACKS.market.keys], 'six titles last, activity\'s first');
  assert.deepEqual(GLYPHS.slice(-6), [...RANK_TRACKS.activity.glyphs, ...RANK_TRACKS.market.glyphs]);
  assert.deepEqual([...RANK_TITLE_KEYS].sort(), [...TITLES.slice(-6)].sort(), 'the law names each');
  for (const k of [...RANK_TITLE_KEYS, ...RANK_GLYPH_KEYS]) assert.match(k, /^[a-z]{1,16}$/, `${k}: a token's word`);
  const kp = await subtle.generateKey({ name: 'Ed25519' }, true, ['sign', 'verify']);
  const nowS = 1_760_000_000;
  const tok = await mintToken({ s: 'acct-rank', n: 'Ranked', k: 'linked', t: 'livinglegend', g: ['compassgold', 'coinsilver'] }, kp.privateKey, { subtle, nowS });
  const read = await verifyToken(tok, kp.publicKey, { subtle, nowS });
  assert.ok(read.ok, read.why);
  assert.deepEqual([read.claims.t, read.claims.g], ['livinglegend', ['compassgold', 'coinsilver']]);
});

test('RANKS IN THE GAME: the row\'s tiers grant every title up to the tier reached and each track\'s highest glyph alone; a word that is no tier grants nothing; a guest holds none', () => {
  assert.deepEqual(rankTiersOf('a2 m1'), { activity: 2, market: 1 });
  for (const bad of ['', 'a4', 'x1', 'a', 'a0', 'm-1', 'a2m1']) assert.deepEqual(rankTiersOf(bad), { activity: 0, market: 0 }, bad);
  assert.deepEqual(rankTitlesHeld('a2 m1').sort(), ['pathfinder', 'peddler', 'wayfarer']);
  assert.deepEqual(rankGlyphsHeld('a2 m3').sort(), ['coingold', 'compasssilver']);
  const row = { id: 'p1', handle: 'Ranked', registered_at: 1_900_000_000, created_at: 1_900_000_000, rank_tiers: 'a3 m2' };
  const held = titlesHeld(row, {});
  for (const t of ['wayfarer', 'pathfinder', 'livinglegend', 'peddler', 'trader']) assert.ok(held.includes(t), t);
  assert.ok(!held.includes('marketmagnate'));
  const glyphs = glyphsOf(row, {}, 1_900_000_000 + 400 * 86_400);
  assert.ok(glyphs.includes('compassgold') && glyphs.includes('coinsilver'));
  assert.ok(!glyphs.includes('compasssilver') && !glyphs.includes('coinbronze'), 'the highest tier\'s glyph alone');
  assert.deepEqual(titlesHeld({ id: 'g1', rank_tiers: 'a3' }, {}).filter((t) => RANK_TITLE_KEYS.includes(t)), [], 'a guest row holds no rank title');
});

test('RANKS IN THE GAME: every rank title and glyph is drawn - its words, its tier\'s colour (Silver and Gold a gradient), a glyph\'s path in its box, a classic mark of its own, its label and its collection entry', () => {
  for (const track of /** @type {const} */ (['activity', 'market']))
    RANK_TRACKS[track].keys.forEach((key, i) => {
      assert.equal(TITLE_TEXT[key], RANK_TITLES[track][i]);
      assert.ok(Array.isArray(TITLE_RGBA[key]), key);
      assert.equal(Boolean(TITLE_GRADIENT[key]), i > 0, `${key}: Silver and Gold a gradient`);
      assert.equal(titleBadge({ title: key })?.text, RANK_TITLES[track][i]);
      assert.equal(rankTierOfTitle(key), i + 1);
      const entry = wardrobeEntry('title', key);
      assert.equal(entry?.src, 'ranks');
      assert.match(entry.how(), track === 'activity' ? /^Play \d[\d,]* hours/ : /^Sell [\d,]+ silver of goods/);
    });
  const marks = new Set();
  for (const g of RANK_GLYPH_KEYS) {
    assert.ok(Array.isArray(GLYPH_RGBA[g]) && typeof GLYPH_PATH[g] === 'string', g);
    const nums = GLYPH_PATH[g].match(/-?\d+(\.\d+)?/g).map(Number);
    assert.ok(nums.every((n) => n >= 0 && n <= 16), `${g}: in its 16-unit box`);
    assert.equal(GLYPH_MARK[g].length, 1);
    const code = GLYPH_MARK[g].charCodeAt(0);
    assert.ok(code > 32 && code < 127, `${g}: a printable mark`);
    marks.add(GLYPH_MARK[g]);
    assert.ok(Array.isArray(GLYPH_DETAIL[g]) && GLYPH_DETAIL[g].length >= 1);
    assert.equal(GLYPH_STROKE[g], false);
    assert.ok(GLYPH_LABEL[g], `${g}: its label`);
    assert.equal(wardrobeEntry('glyph', g)?.src, 'ranks');
  }
  assert.equal(marks.size, 6, 'each a mark of its own');
  const others = Object.entries(GLYPH_MARK).filter(([k]) => !RANK_GLYPH_KEYS.includes(k)).map(([, m]) => m);
  assert.ok([...marks].every((m) => !others.includes(m)), 'no other glyph\'s mark');
  assert.equal(sourceName('ranks'), 'The Ranks');
});

test('RANKS IN THE GAME: a worn rank title paints its wearer\'s name - Bronze its colour, Silver a gradient on the letters, Gold the same and moving; any other title nothing', () => {
  const bronze = rankNamePaint('peddler');
  assert.equal(bronze.paint.color, `#${RANK_BRONZE.slice(0, 3).map((c) => Math.round(c * 255).toString(16).padStart(2, '0')).join('')}`);
  assert.equal(bronze.shimmer, false);
  const silver = rankNamePaint('pathfinder');
  assert.match(silver.paint.backgroundImage, /^linear-gradient/);
  assert.equal(silver.paint.webkitTextFillColor, 'transparent');
  assert.equal(silver.paint.textShadow, 'none', 'a text-shadow would paint over the clipped gradient');
  assert.equal(silver.shimmer, false);
  const gold = rankNamePaint('marketmagnate');
  assert.equal(gold.shimmer, true);
  const stops = gold.paint.backgroundImage.match(/#[0-9a-f]{6}/g);
  assert.equal(stops[0], stops.at(-1), 'Gold ends as it begins, so its light loops without a seam');
  for (const none of ['founder', '', null, 'nothing']) {
    const p = rankNamePaint(none);
    assert.ok(Object.values(p.paint).every((v) => v === '') && !p.shimmer, String(none));
  }
  assert.equal(NAME_SHIMMER_CLASS, 'dfname-shimmer');
});

test('RANKS IN THE GAME: the live thresholds are the law\'s defaults, so the Collections words say what the service grants; the market\'s Gold is beyond any one sale', () => {
  const toml = readFileSync(new URL('../../server-account/wrangler.toml', import.meta.url), 'utf8');
  const live = (name) => /** @type {RegExpExecArray} */ (new RegExp(`^${name} = "([^"]+)"`, 'm').exec(toml))[1];
  assert.equal(live('RANK_ACTIVITY_HOURS'), RANK_TRACKS.activity.defaults.join(','));
  assert.equal(live('RANK_MARKET_SILVER'), RANK_TRACKS.market.defaults.join(','));
  assert.deepEqual([...RANK_TRACKS.market.defaults], [250_000, 2_500_000, 25_000_000]);
  assert.ok(RANK_TRACKS.market.defaults[2] > MARKET_PRICE_MAX, 'no single sale reaches Gold');
  assert.match(wardrobeEntry('title', 'marketmagnate').how(), /25,000,000/);
  assert.match(wardrobeEntry('title', 'peddler').how(), /250,000/);
});

test('RANKS IN THE GAME: a tier found is written on the account row, so the token\'s mint reads it there', async () => {
  const r = await pdaRig({ RANK_ACTIVITY_HOURS: '1,2,3', RANK_MARKET_SILVER: '100,200,300' });
  const a = await r.registered('Rowena');
  r.raw.prepare('UPDATE players SET played_s = ? WHERE id = ?').run(2 * 3600, a.id);
  const now = r.nowS();
  r.raw
    .prepare(
      `INSERT INTO market_sales (buyer, rid, char_id, listing, seller, kind, units, price, total, tax, from_region, to_region, arrives_at, at, day, n)
       VALUES (?, 'r1', 'c', 'l', ?, 'material', 1, 300, 300, 0, 0, 0, ?, ?, 0, 'n')`,
    )
    .run(a.id, a.id, now - 600, now - 600);
  await countSales(r.ctx());
  await findTiers(r.ctx(), r.env, true);
  assert.equal(r.raw.prepare('SELECT rank_tiers FROM players WHERE id = ?').get(a.id).rank_tiers, 'a2 m3');
  const row = r.raw.prepare('SELECT * FROM players WHERE id = ?').get(a.id);
  assert.ok(titlesHeld(row, {}).includes('marketmagnate'));
});
