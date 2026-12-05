// AUDIT FOE-KEEPS (2026-10-24, bible/01-Overview/audits/Audit-Foe-Keeps.md - the owner, of FOE-KEEPS: "Audit this").
// Five cold lanes on frozen snapshots of 099949918; each finding fixed here is pinned under its id.
//   H1 (L1, P1, E5): a kill whose referee word came late - a hidden tab hears its socket and runs no frame, or a foe's
//     blow killed me on my own machine while a player's, in flight, reached the referee first - was read as a foe's
//     death: the remains took the kill's tenth and the rise the usual tenth again, under "You keep what you carry".
//     The kill is now the referee's word itself, whenever it comes (wildZone.js wildDeathAtHand), and the rise reads it.
//   H2: the same word makes a zone's death of one whose first dead frame found no room (the socket reconnecting).
//   H4: a Resurrect after a kill said the gold it claimed stayed in the purse - it lay in the remains.
//   O1, H5: the foe's-death line said "You keep what you carry" over the tenth the same death claims, and over a
//     revenant's theft at the rise - now "Nothing dropped".
//   O4: the tutorial's open-zone page named the mountains alone and said the bag and cart lost whole at a kill.
//   O5: Hungarian's article before a vowel.
import '../../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { setWildDeath, wildDeath, wildDeathLines, wildDeathAtHand, wildDeathKill, wildFallHeard, WILD_TEXT } from '../../../src/systems/wild/wildZone.js';
import * as tm from '../../../src/systems/textManager.js';
import { TUTORIALS } from '../../../src/systems/tutorialCatalogue.js';
import { ETHER_WILD_TEXT } from '../../../src/systems/wild/etherWild.js';   // the sea registers its words: the zone's only ground
import { hostText } from '../../hostText.mjs';

const rd = (p) => readFileSync(new URL(`../../../${p}`, import.meta.url), 'utf8');
const FELL = { r: '0123456789ab', by: 'peer-0002', room: 'world:400,120', at: 1 };
/** The death screen's last line: the sea's rise after ten seconds. */
const HOLD = ETHER_WILD_TEXT.deathHold();

test('AUDIT FOE-KEEPS H1 THE KILL IS THE REFEREE\'S WORD, WHENEVER IT COMES: heard before the first dead frame, it stands through it; heard after, it makes the death a kill and names its killer on the screen; a take against my receipt makes one; only the death\'s end clears it - and a foe\'s death is none (mutants: the word unkept; the screen unnamed; the take no kill; the clear left out)', () => {
  setWildDeath(null);
  // a foe's death: no word
  setWildDeath({ killer: null, dropped: 0 });
  assert.equal(wildDeathKill(), false);
  assert.deepEqual(wildDeathLines(), [WILD_TEXT.deathKept(), HOLD]);
  setWildDeath(null);
  // the word before the first dead frame (the frame found no fresh name - the old 15 s window)
  wildDeathAtHand(FELL, 'Borin');
  assert.equal(wildDeathKill(), true);
  assert.deepEqual(wildFallHeard(), FELL, 'the fall kept for the worn offer');
  setWildDeath({ killer: null, dropped: 0 });
  assert.equal(wildDeathKill(), true, 'the first dead frame keeps the word');
  assert.equal(wildDeath().kill, true);
  assert.deepEqual(wildDeathLines(), [WILD_TEXT.deathPvp(null), HOLD], 'a kill on the screen - never "Nothing dropped"');
  setWildDeath(null);
  assert.deepEqual([wildDeathKill(), wildFallHeard(), wildDeath()], [false, null, null], 'the death\'s end clears it');
  // the word after the first dead frame (a foe's blow first on my machine, a player's first at the referee)
  setWildDeath({ killer: null, dropped: 0 });
  wildDeathAtHand(FELL, 'Borin');
  assert.deepEqual([wildDeathKill(), wildDeath().killer, wildDeath().kill], [true, 'Borin', true], 'named from then on');
  assert.deepEqual(wildDeathLines(), [WILD_TEXT.deathPvp('Borin'), HOLD]);
  wildDeathAtHand(null, 'Cyrus');
  assert.equal(wildDeath().killer, 'Borin', 'a second word renames nobody');
  assert.deepEqual(wildFallHeard(), FELL, 'and keeps the fall');
  setWildDeath(null);
  // a take against my receipt, the word itself missed (a socket that reconnected between the two)
  setWildDeath({ killer: null, dropped: 0 });
  setWildDeath({ killer: null, kill: true, dropped: 3 });
  assert.equal(wildDeathKill(), true);
  assert.deepEqual(wildDeathLines(), [WILD_TEXT.deathPvp(null), WILD_TEXT.deathDrop(3), HOLD]);
  setWildDeath(null);
});

test('AUDIT FOE-KEEPS H1 H2 H4 THE HOST: the referee\'s fall goes to the zone\'s word, never a window the first dead frame must meet; the rise skips the usual tenth at a kill and rises out of the zone at one whose death found no room; a take is a kill; a Resurrect after a kill spares nothing it did not (mutants: the window back; the rise reading the screen\'s name; the take no kill; the Resurrect reading the stated loss)', () => {
  const w = hostText('src/scenes/world.js');   // PIN MOVED (HOST-SPLIT): my take's answer in scenes/wildDropHost.js, read with its host
  assert.ok(w.includes('      wildDeathAtHand({ r: g.r, by: g.by, room, at: Date.now() }, peerName(g.by));'), 'my fall, the referee\'s word, kept beside the kill');
  assert.ok(!/_wildFell\b/.test(w), 'no second copy of the fall in the host');
  assert.ok(w.includes('    const fell = wildFallHeard();'), 'the first dead frame reads any fall since the last rise');
  assert.ok(!w.includes('15_000 ? _wildFell'), 'no 15-second window');
  assert.ok(w.includes('    const wildRise = !!wildDeath() || wildDeathKill(), wildKilled = wildDeathKill();'), 'the rise reads the kill');
  assert.ok(w.includes('    if (dd) setWildDeath({ killer: dd.killer, kill: true, dropped:'), 'my take is a kill');
  assert.ok(w.includes('      const wildSite = wildRise ? wildRiseSite(px) : null;'), 'a zone\'s death rises at its own site');
  assert.ok(w.includes('  const wildRiseSite = (px) => (etherSea && inEther(px.x, px.y) ? etherRiseSite(px.x, px.y) : null);'), 'the sea\'s nearest freeport, a kill or a foe\'s death alike');
  const rez = /function resurrectInPlace\(rez\) \{[\s\S]*?\n {2}\}/.exec(w)?.[0] ?? '';
  assert.match(rez, /if \(_respawning\) return;\n\s+const spared = wildDeathKill\(\) \? 0 : statedDeathLoss\(\) \?\? 0;[^\n]*\n\s+wildGhostEnd\(\);/, 'read before the death ends');
  assert.ok(rez.includes('if (spared > 0) townTalk.say(RESURRECT_TEXT.spared(spared));'));
});

test('AUDIT FOE-KEEPS O1 H5 O4 O5 THE WORDS: a foe\'s death says nothing dropped - true beside the tenth it claims and a revenant\'s theft; the tutorial names the open sea, the zone\'s only ground, the cart only while it is with you, the tenth of a kill and of any other death, in the player\'s language and within a popup\'s sixty words (TUT1); Hungarian\'s "Az" (mutants: the page\'s words read once)', () => {
  assert.equal(WILD_TEXT.deathKept(), 'Nothing dropped. You pay the usual death penalty.');   // PIN MOVED (PVP-WORDS): 'Nothing dropped. Only another player\'s kill drops what you carry.'
  assert.doesNotMatch(WILD_TEXT.deathKept(), /keep/i, 'never "you keep" - the same death claims a tenth of the purse');
  const page = () => TUTORIALS.find((p) => p.id === 'wild-zone');
  assert.deepEqual(page().body, [
    // the open sea alone: Cyrodiil is a province like any other, in English and German alike
    'Players may fight one another on the open Eltheric Ocean, where monsters are tougher and spoils richer.',
    'If another player kills you there, nothing drops. They may take one uninsured worn piece, or else one policy\'s gold, or else a tenth of your coin and letters of credit. Any other death costs the usual tenth.',
  ]);   // PIN MOVED (PVP-WORDS, PVP-REWARD): 'If another player kills you there, your bag drops with a tenth of your gold, and they may take one worn item. ...'   // PIN MOVED (STORE-KEEPS, WILD-INSURE, 2026-10-26): the cart and the packs are storage, kept; insured gear kept - PIN MOVED (TUT1): "companions' packs", the page under sixty words
  tm.patchLocaleTable('de', 'Port_Strings', tm.loadStringTableCsv(rd('locales/de/Port_Strings.csv')));
  try {
    tm.setLocale('de');
    assert.match(page().body[0], /^Auf dem offenen Eltheric-Ozean dürfen Spieler/);
    assert.doesNotMatch(page().body[0], /Cyrodiil/);
    assert.equal(WILD_TEXT.deathKept(), 'Nichts fällt zu Boden. Du zahlst den üblichen Preis des Todes.');   // PIN MOVED (PVP-WORDS): 'Nichts fällt zu Boden. Was du trägst, fällt nur, wenn dich ein Spieler tötet.'
  } finally { tm.setLocale(tm.BASE_LOCALE); }
  assert.match(rd('locales/hu/Port_Strings.csv'), /^sea\.wild\.chipTip,"Az \{word\}-óceán /m);
  // a short line: the classic face draws it unwrapped (AUDIT FOE-KEEPS O2 - the Indonesian ran past a phone's width)
  for (const lang of ['id', 'de', 'fi', 'fr', 'tr']) {
    const row = tm.loadStringTableCsv(rd(`locales/${lang}/Port_Strings.csv`)).find(([k]) => k === 'wild.death.kept');
    assert.ok(row && row[1].length <= 80, `${lang}: ${row?.[1].length}`);
  }
});

test('AUDIT FOE-KEEPS E3 THE FLEET ON THE OPEN SEA (the owner, asked: "Refuse on the open sea"): no Summon and no Send away into, out of or about its PvP waters - the player there, or the ship standing there - while it is a zone; in Veilhaven\'s peace and offline as before (mutants: the refusal unread; the ship\'s waters unread; the zone\'s word unread)', async () => {
  const { createFleetHost } = await import('../../../src/scenes/fleetHost.js');
  const F = await import('../../../src/systems/fleet.js');
  const { veilhaven } = await import('../../../src/world/ethericSea.js');
  const vh = veilhaven(), peace = { X: vh.px, Y: vh.py }, open = { X: vh.px - 60, Y: vh.py };   // ring II, west of her
  const SUMMON = 'Not on the open sea. Sail the ship there yourself.', AWAY = 'Not on the open sea. The crew won\'t sail it through without you.';
  const run = ({ me, hers, sea = true }) => {
    F._resetFleetForTests();
    F.knowShip(901, 2, 0, 1000);
    const boat = { uid: 901, hull: 2, variant: 0, crewed: true, GameObject: { activeSelf: false, position: [0, 0, 0] }, MapPixel: { ...hers } };
    const host = createFleetHost({ csa: () => ({ AllBoats: [boat], isSailing: () => false, state: {}, LayUpBoat: () => true, SummonBoat: () => null }), naval: () => null, pack: () => [], where: () => ({ inside: false, pixel: { ...me }, sea }), nearPort: () => true, nearestPort: () => ({ name: 'Veilhaven', ether: true }), veilApart: () => false });
    return { summon: host.act(901, 'summon').text, away: host.act(901, 'away').text };
  };
  assert.deepEqual(run({ me: open, hers: open }), { summon: SUMMON, away: AWAY }, 'about the open sea: risen at a freeport there, her where she was left');
  assert.deepEqual(run({ me: peace, hers: open }), { summon: SUMMON, away: AWAY }, 'out of it, to the peace');
  assert.equal(run({ me: open, hers: peace }).summon, SUMMON, 'into it');
  const calm = run({ me: peace, hers: peace });
  assert.ok(calm.summon !== SUMMON && calm.away !== AWAY, 'in Veilhaven\'s peace, as before');
  const off = run({ me: open, hers: open, sea: false });
  assert.ok(off.summon !== SUMMON && off.away !== AWAY, 'no zone (offline, or no relay refereeing it): as before');
  F._resetFleetForTests();
  assert.ok(rd('src/scenes/world.js').includes("feet: dwPlayerObjectPosition(), sea: !!online?.wildOk && !!etherSea };"), 'the host says when the open sea is a zone');
});

test('AUDIT FOE-KEEPS LETTERS-TENTH (the owner left it to the audit: "Your choice"): with the fallen\'s word a kill takes a tenth of each letter of credit\'s worth into the remains\' one gold pile, as it takes the coin\'s, and the letter stays; the game lowers its own letter by exactly that and says it; a quest\'s letter, one the ledger keeps and one worth under ten pay nothing; without the word the letters drop whole as before (mutants: the word unread; the share whole; the letter dropped too; the game\'s letter unlowered; the line unsaid)', async () => {
  const { takeWildDeath, wildTakeTook, WILD_FALL_LETTERS } = await import('../../../src/systems/wild/wildDropLaw.js');
  const { wildFallWords } = await import('../../../src/systems/wild/wildDeath.js');
  const { letterOfCredit } = await import('../../../src/systems/inventory.js');
  const { wildLettersOf } = await import('../../../src/systems/wild/wildZone.js');
  await import('../../../src/systems/item/itemLaw.js');
  const sheet = () => {
    const big = { ...letterOfCredit(50_000), uid: '00000000000000c1' }, tiny = { ...letterOfCredit(7), uid: '00000000000000c2' };
    const quest = { ...letterOfCredit(9_000), uid: '00000000000000c3', questItem: true }, barred = { ...letterOfCredit(20_000), uid: '00000000000000c4' };
    return { goldPieces: 1000, items: [big, tiny, quest, barred], wagonItems: [] };
  };
  const keep = (it) => it.uid === '00000000000000c4';
  const e = sheet(), twin = sheet();
  const d = takeWildDeath(e, -1, keep, null, { letters: true });
  assert.deepEqual(d.gold, { purse: 100, letters: { '00000000000000c1': 5_000 } });   // PIN MOVED (STORE-KEEPS): no cart's share to say
  assert.deepEqual(d.taken.map((it) => [it.group, it.stackCount]), [['Currency', 100 + 5_000]], 'one pile: the purse\'s tenth and the letter\'s - no letter taken');
  assert.deepEqual(e.items.map((it) => it.value), [45_000, 7, 9_000, 20_000], 'the letter lowered by its tenth, the rest whole, every one still in the wallet');
  // the game's own take: exactly that, by the letter's id
  const out = wildTakeTook(twin, [], d.gold);
  assert.deepEqual(twin.items.map((it) => it.value), [45_000, 7, 9_000, 20_000]);
  assert.equal(twin.goldPieces, 900);
  assert.deepEqual(wildLettersOf(out), { n: 0, gold: 0, tenth: 5_000 });
  setWildDeath({ killer: 'Borin', dropped: 1, letters: out });
  assert.ok(wildDeathLines().includes('A tenth of your letters of credit, 5,000 gold, lies where you fell.'));
  setWildDeath(null);
  // without the word: whole, as before (a game from before it)
  const old = sheet();
  const od = takeWildDeath(old, -1, keep, null);
  assert.equal(od.gold.letters, undefined);
  assert.deepEqual(od.taken.filter((it) => it.uid).map((it) => [it.uid, it.value]), [['00000000000000c1', 50_000], ['00000000000000c2', 7]], 'dropped whole');
  // my game says the word
  assert.equal(WILD_FALL_LETTERS, 1);
  assert.equal(wildFallWords().letters, WILD_FALL_LETTERS);   // PIN MOVED (STORE-KEEPS): the words carry no wagon
});

// PIN MOVED (PVP-NO-TENTH): a kill takes a tenth only as its last roll - no worn piece, no policy, a room that collects -
// and the purse pays first, the letter only what the purse cannot
test('AUDIT FOE-KEEPS LETTERS-TENTH THROUGH THE SERVICE: the fallen\'s own ask with the word takes the letter\'s share of the last roll off the record and answers it by the letter\'s id; asked again, the same; without the word, the purse alone and the letter whole; a seizure - which no game applies - takes the share (mutants: the service\'s word unread; the answer\'s letters unsaid; a seizure taking it whole)', async () => {
  const { standService } = await import('../../accountDb.mjs');
  const { seatRealm } = await import('../../realmSeat.mjs');
  const { mintWildReceipt, WILD_FALL_GRACE_S } = await import('../../../src/net/wild/wildReceipt.js');
  const { worldRoom } = await import('../../../src/net/wire.js');
  const { letterOfCredit } = await import('../../../src/systems/inventory.js');
  await import('../../../src/systems/item/itemLaw.js');
  const CELL = worldRoom(400, 120), nowS = () => Math.floor(Date.now() / 1000);
  const stand = async () => {
    const svc = await standService();
    const ria = await svc.registered('Riadne'), bo = await svc.registered('Borin');
    const R = await seatRealm(svc.env, ria.secret, 'Riadne', { name: 'Riadne', level: 9, goldPieces: 1000, items: [{ ...letterOfCredit(50_000), uid: '00000000000000c1' }], wagonItems: [] });
    const rec = () => JSON.parse(new TextDecoder().decode(svc.env.SAVES._map.get(svc.env.DB._raw.prepare('SELECT obj FROM realm_characters WHERE id = ?').get(R.id).obj)));
    const receipt = (o = {}) => mintWildReceipt({ f: ria.id, c: R.id, k: bo.id, r: '0123456789d1', w: -1, ...o }, svc.gatePriv, { subtle: globalThis.crypto.subtle, nowS: o.nowS ?? nowS() });
    const fall = (body, who = ria) => svc.call('/v1/wild/fall', { room: CELL, collect: 1, ...body }, who.secret);
    return { R, bo, rec, receipt, fall };
  };
  const s = await stand();
  const rc = await s.receipt();
  const res = await s.fall({ receipt: rc, realm: s.R.at(), packs: 1, letters: 1 });
  assert.equal(res.status, 200, JSON.stringify(res.body));
  assert.deepEqual(res.body.gold, { purse: 1_000, cart: 0, letters: { '00000000000000c1': 4_100 } }, 'a tenth of 51,000: the purse whole, the letter the rest');
  assert.deepEqual(res.body.took, [], 'no piece taken');
  assert.equal(res.body.items.find((it) => it.group === 'Currency').stackCount, 5_100, 'the killer\'s gold');
  assert.deepEqual([s.rec().goldPieces, s.rec().items.map((it) => it.value)], [0, [45_900]], 'off the record, the letter kept');
  const again = await s.fall({ receipt: rc, realm: s.R.at(), packs: 1, letters: 1 });
  assert.deepEqual(again.body.gold, res.body.gold, 'asked again, the same answer');
  // a tab from before the word
  const o = await stand();
  const od = (await o.fall({ receipt: await o.receipt(), realm: o.R.at(), packs: 1 })).body;
  assert.deepEqual([od.gold.letters, od.gold.purse, o.rec().goldPieces], [undefined, 100, 900], 'the purse\'s tenth alone');
  assert.deepEqual([od.took, o.rec().items.map((it) => it.value)], [[], [50_000]], 'the letter kept whole - the bag drops nothing (PIN MOVED, PVP-REWARD: it dropped whole, as that game would apply)');
  // the killer's seizure past the grace
  const k = await stand();
  const sz = await k.fall({ receipt: await k.receipt({ nowS: nowS() - WILD_FALL_GRACE_S - 1 }) }, k.bo);
  assert.equal(sz.status, 200, JSON.stringify(sz.body));
  assert.deepEqual(sz.body.gold.letters, { '00000000000000c1': 4_100 });
  assert.deepEqual(k.rec().items.map((it) => it.value), [45_900]);
});
