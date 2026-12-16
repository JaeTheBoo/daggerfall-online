// Made-up answers for the staff tabs, in the shapes the staff routes answer, for a page asked to show made-up numbers
// (`?mock=1`, or a developer's own machine with no service). An act answers as done and changes nothing.
import { reportsMockData } from './reportsMock.js';
import { settlementsMockData } from './settlementsMock.js';
import { itemMockData } from './itemMock.js';
import { moderationMockData } from './moderationMock.js';
import { gatherTablesMockData } from './gatherTablesMock.js';
import { STAFF_GRANTS } from '../../src/net/staffGrants.js';

/** Each other tab's own made-up answers, asked before this file's. */
const TAB_MOCKS = Object.freeze([reportsMockData, settlementsMockData, itemMockData, moderationMockData, gatherTablesMockData]);

const HOUR = 3600;
const DAY = 24 * HOUR;

/** The answer a staff route would give. @param {string} path @param {any} body @param {number} nowMs */
export function actionsMockAnswer(path, body = {}, nowMs = Date.now()) {
  if (path.startsWith('/v1/staff/chat/')) return chatMockAnswer(path, body, nowMs);
  const nowSeconds = Math.floor(nowMs / 1000);
  let data = null;
  for (const tabMock of TAB_MOCKS) {
    data = tabMock(path, body, nowSeconds);
    if (data) break;
  }
  data ??= mockData(path, body, nowSeconds);
  return data ? { ok: true, data, status: 200 } : { ok: false, error: 'not-found', status: 404 };
}

const account = (id, name) => ({ id, name });
/** Makes one made-up character's row. */
const rowMaker = (nowSeconds) => (id, name, level, className, race, owner, playing, savedAgo, more = {}) => ({
  id, name, level, className, race, playing, dead: false, held: null, heldUntil: null, lawStrikes: 0, wealth: level * 900, review: null, seq: 12,
  savedAt: nowSeconds - savedAgo, seatedAt: playing ? nowSeconds - 120 : null, createdAt: nowSeconds - 40 * DAY, account: owner, ...more,
});

/** The made-up characters: two in play, three resting. */
function characters(nowSeconds) {
  const row = rowMaker(nowSeconds);
  return [
    row('r00000000000000000001', 'Copyhand', 14, 'Nightblade', 'Dark Elf', account('mock000004', 'Copyhand'), true, 60, { held: 'law', lawStrikes: 2, wealth: 90_000 }),
    row('r00000000000000000002', 'Sela the Quick', 9, 'Bard', 'Breton', account('mock000002', 'Sela'), true, 300),
    row('r00000000000000000003', 'Orvald', 21, 'Knight', 'Nord', account('mock000003', 'Orvald'), false, 5 * HOUR),
    row('r00000000000000000004', 'Brenna', 4, 'Healer', 'Redguard', account('mock000005', 'Brenna'), false, 3 * DAY),
    row('r00000000000000000005', 'Talis', 30, 'Spellsword', 'High Elf', account('mock000006', 'Talis'), false, 12 * DAY, { dead: true }),
  ];
}

/** How many made-up characters are held beside Copyhand, so the holds fill more than one page. */
const MORE_HELD = 22;
const HOLD_KINDS = Object.freeze(['staff', 'budget', 'law']);

/** The made-up characters in a trade hold: Copyhand, then more of each kind, every fifth account struck and one banned. */
function heldCharacters(nowSeconds) {
  const row = rowMaker(nowSeconds);
  const more = Array.from({ length: MORE_HELD }, (_, index) => {
    const name = `Held ${index + 1}`;
    return row(`h${String(index + 1).padStart(20, '0')}`, name, 3 + index, 'Thief', 'Khajiit', account(`mock1${String(index).padStart(5, '0')}`, `Holder ${index + 1}`), false, (index + 3) * HOUR, { held: HOLD_KINDS[index % 3] });
  });
  return [characters(nowSeconds)[0], ...more];
}

/** A held character as /v1/staff/trade-holds lists it. */
function heldMockRow(character, index, nowSeconds) {
  const since = nowSeconds - (index + 1) * 7 * HOUR;
  const strikes = index === 0 ? 3 : index % 5 === 0 ? 1 : 0;
  return {
    id: character.id, name: character.name, account: character.account, held: character.held, since, until: index === 0 ? since + 7 * DAY : null,
    allowance: character.held === 'budget' ? -1250 * index : 4000, playing: character.playing, dead: false,
    found: character.held === 'law' ? [{ code: 'provenance', piece: 'Longsword', count: 1 }, { code: 'gold', piece: null, count: 1 }] : [],
    staffNote: character.held === 'staff' ? { act: 'hold', by: 'Mock Admin', note: 'Looking into a trade', at: since } : null,
    standing: { strikes, next: [30, 1440, 10_080, 'ban'][strikes], mutedUntil: 0, bannedUntil: index === 4 ? nowSeconds + 6 * DAY : 0, banForever: false },
  };
}

/** A made-up character's pieces: two worn, three carried. */
const pieces = () => [
  { where: 'carried', li: 0, i: 0, name: 'Ebony Longsword', t: 120, group: 'Weapons', material: 6, materialName: 'Ebony', quality: 5, count: 1, worth: 4200, slot: 'RightHand', key: 'mock-key-1', cond: [880, 1000], enchantments: [{ type: 2, param: 0, name: 'Cast When Strikes', setting: 'Shock' }], locked: true, flags: ['provenance'] },
  { where: 'carried', li: 0, i: 1, name: 'Steel Cuirass', t: 102, group: 'Armor', material: 1, materialName: 'Steel', quality: 3, count: 1, worth: 900, slot: 'ChestArmor', key: 'mock-key-2', cond: [400, 500] },
  { where: 'carried', li: 0, i: 2, name: 'Potion of Healing', t: 78, group: 'UselessItems2', material: null, materialName: null, quality: 1, count: 6, worth: 180, slot: null, key: null },
  { where: 'bag', li: 1, i: 0, name: 'Letter of Credit', t: 205, group: 'MiscItems', material: null, materialName: null, quality: 1, count: 1, worth: 5000, slot: null, key: 'mock-key-3', value: 5000 },
  { where: 'wagon', li: 2, i: 0, name: 'Silver Dagger', t: 113, group: 'Weapons', material: 2, materialName: 'Silver', quality: 2, count: 1, worth: 350, slot: null, key: 'mock-key-4' },
];

function mockData(path, body, nowSeconds) {
  if (path === '/v1/staff/me') {
    return { session: 'mock-staff-session', role: 'admin', positions: [], grants: [...STAFF_GRANTS], handle: 'Mock Admin', owner: false, expiresAt: nowSeconds + 8 * HOUR };
  }
  if (path === '/v1/staff/characters') {
    const word = typeof body.q === 'string' ? body.q.trim().toLowerCase() : '';
    const shown = characters(nowSeconds)
      .filter((row) => (body.inactive === true ? !row.playing : row.playing))
      .filter((row) => !word || row.name.toLowerCase().startsWith(word) || row.account.name.toLowerCase().startsWith(word));
    return { characters: shown, inactive: body.inactive === true, next: null, inPlay: characters(nowSeconds).filter((row) => row.playing).length };
  }
  if (path === '/v1/staff/trade-holds') {
    const held = heldCharacters(nowSeconds).map((character, index) => heldMockRow(character, index, nowSeconds));
    const from = Number.isSafeInteger(body.from) ? body.from : 0;
    const next = from + (body.size ?? held.length);
    return { characters: held.slice(from, next), next: next < held.length ? next : null, total: held.length };
  }
  const character = [...characters(nowSeconds), ...heldCharacters(nowSeconds)].find((row) => row.id === body.id) ?? characters(nowSeconds)[0];
  if (path === '/v1/staff/character') {
    return {
      character: { ...character, claimedLevel: character.level, trustedLevel: character.level - (character.held ? 2 : 0), deadAt: character.dead ? nowSeconds - DAY : null, deadWhy: character.dead ? 'fell' : null },
      account: { id: character.account.id, name: character.account.name, handle: character.account.name, lastOnline: character.savedAt, online: character.playing, registeredAt: nowSeconds - 60 * DAY },
      location: { pixel: { x: 207, y: 213 }, key: 'world', indoors: false, dungeon: false },
      gold: { purse: 12_400, banks: 30_000 },
      renown: { xp: 5200, level: 6 },
      silver: { balance: 340, of: 'account' },
      standing: { strikes: character.held ? 2 : 0, mutedUntil: 0, bannedUntil: 0, banForever: false, banReason: null, frozenUntil: 0 },
      saved: true,
    };
  }
  if (path === '/v1/staff/character/trends') {
    const days = [1, 7, 30].includes(body.days) ? body.days : 7;
    const from = Math.floor((nowSeconds - days * DAY) / HOUR) * HOUR;
    const hours = Array.from({ length: Math.min(days * 24, 200) }, (_, index) => from + Math.floor((index * days * DAY) / Math.min(days * 24, 200)));
    return {
      days,
      from,
      gold: { of: 'character', points: hours.map((hour, index) => [hour, 2000 + index * 40 + (index > hours.length * 0.7 ? 6000 : 0)]) },
      level: { of: 'character', points: hours.map((hour, index) => [hour, 8 + Math.floor(index / 30)]) },
      renown: { of: 'account', points: hours.filter((_, index) => index % 5 === 0).map((hour, index) => [hour, 40 + (index % 4) * 25]) },
      silver: { of: 'account', points: Array.from({ length: days }, (_, index) => [(Math.floor(from / DAY) + index) * DAY, 20 + index * 3, index % 3 === 0 ? 15 : 0]) },
    };
  }
  if (path === '/v1/staff/character/items') {
    return {
      character: { id: character.id, name: character.name, account: character.account },
      seq: 12,
      saved: true,
      playing: character.playing,
      items: pieces(),
      held: [{ evidence: 'mock-evidence-1', name: 'Daedric Helm', key: 'mock-key-9', note: 'Seen copied in the trade log', by: 'Mock Admin', at: nowSeconds - 2 * HOUR }],
    };
  }
  if (path === '/v1/staff/item/revoke' && body.confirm !== true) {
    const piece = pieces().find((item) => item.li === body.at?.[0] && item.i === body.at?.[1]) ?? pieces()[0];
    return { character: { id: body.id, name: character.name, account: character.account }, seq: 12, at: body.at, piece: { name: piece.name }, key: piece.key, worth: piece.worth, contested: !!piece.locked, trail: null, playing: character.playing };
  }
  if (path === '/v1/staff/character/transfer' && body.confirm !== true) {
    return {
      preview: true,
      character: { id: character.id, name: character.name, seq: character.seq, playing: character.playing },
      from: character.account,
      to: { id: 'mock000009', name: typeof body.to === 'string' && body.to ? body.to : 'Mock Account', characters: 2, most: 6 },
      refusals: character.dead ? ['dead'] : [],
      moves: { homes: 1, item_uids: 14, prof_stores: 6, renown_tracks: 1, guild_members: 1 },
      total: 23,
    };
  }
  if (path === '/v1/staff/aurum/give') {
    const amount = Number.isSafeInteger(body.amount) ? body.amount : 0;
    const balance = 1200;
    if (body.confirm !== true) return { preview: true, account: character.account, amount, balance, after: balance + amount, most: 50_000 };
    return { ok: true, given: amount, again: false, balance: balance + amount };
  }
  if (path.startsWith('/v1/staff/')) return { ok: true };
  return null;
}

/** The chat box's made-up answers: a few World lines, a red one among them, and a red line said answers as sent. */
function chatMockAnswer(path, body, nowMs) {
  if (path === '/v1/staff/chat/red') {
    const text = typeof body?.text === 'string' ? body.text.trim() : '';
    return text ? { ok: true, data: { ok: true, reached: 3 }, status: 200 } : { ok: false, error: 'chat-text', status: 400 };
  }
  const minute = 60_000;
  return {
    ok: true,
    status: 200,
    data: {
      lines: [
        { at: nowMs - 9 * minute, name: 'Grimbold', sub: 'mock000001', text: 'Anyone for the Daggerfall gate tonight?', red: false },
        { at: nowMs - 7 * minute, name: 'Sela the Quick', sub: 'mock000002', text: 'Count me in.', red: false },
        { at: nowMs - 5 * minute, name: null, sub: null, text: 'The server restarts in ten minutes.', red: true },
        { at: nowMs - 2 * minute, name: 'Orvald', sub: 'mock000003', text: 'Selling an ebony longsword, cheap.', red: false },
      ],
    },
  };
}
