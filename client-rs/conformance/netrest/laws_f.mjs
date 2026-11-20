// The books' chat words and audit lines, Renown's kill credit and report answers, the Roll's stop, the wedding's words,
// the staff panel's tags and the books' fixed words, held to the JS: client-rs/crates/dfo-netrest/tests/laws_f.rs reads
// fixtures/netrest/laws_f.json. Run: node client-rs/conformance/netrest/laws_f.mjs
import { netCases } from './cases.mjs';
import * as NB from '../../../src/net/noticeBook.js';
import * as HB from '../../../src/net/npcHallBook.js';
import * as TB from '../../../src/net/townEconBook.js';
import * as WB from '../../../src/net/writBook.js';
import * as RT from '../../../src/net/renownTracker.js';
import * as RO from '../../../src/net/npcRollTracker.js';
import * as WS from '../../../src/net/wedSession.js';
import * as SH from '../../../src/net/staffHook.js';
import * as SM from '../../../src/net/staffMap.js';
import * as SC from '../../../src/net/staffChat.js';
import * as MB from '../../../src/net/motherlodeBook.js';
import * as PC from '../../../src/net/playClock.js';

const { add, write } = netCases();
let s0 = 0xf00f;
const rnd = () => (s0 = (Math.imul(s0, 1103515245) + 12345) >>> 0) / 4294967296;
const ri = (lo, hi) => lo + Math.floor((hi - lo + 1) * rnd());
const pick = (a) => a[ri(0, a.length - 1)];

// ── the books' chat words ──
const id16 = 'abcdefghijklmnop';
for (const t of ['/note', '/note remove', `/note remove ${id16}`, `/NOTE  REMOVE  ${id16} `, `/note remove ${id16} x`, '/note remove short', `/note delete ${id16}`, '/notes remove x', 'note remove', `/note\tremove\t${id16}`])
  add('nb.parse', [t], NB.parseNoteCommand(t));
for (const t of ['/hall', '/hall audit', '/HALL Audit', '/hall audit 2', '/hall strike', '/hall strike 123', '/hall strike 4294967295', '/hall strike 4294967296', '/hall strike -5', '/hall strike 1.5',
  '/hall strike 12 x', '/hall strike 0', '/halls audit', '/hall nope', '/hall strike 007'])
  add('hb.parse', [t], HB.parseHallCommand(t));
for (const t of ['/town', '/town audit', '/town audit 1', '/town audit 9999', '/town audit 10000', '/town audit 0', '/town audit 3 x', '/town strike 5', '/town strike 0', '/town strike 4294967295',
  '/town strike 4294967296', '/towns audit', '/town Strike  77 ', '/town audit 0012'])
  add('tb.parse', [t], TB.parseTownCommand(t));
const hallData = [null, {}, { ignored: 3, towns: [] }, { towns: [{ key: 5, audit: false }] },
  { towns: [{ key: 123456, audit: true, state: 'open', witnesses: 3, factions: [41, 42] }, { key: 9, audit: 1, state: 'struck', witnesses: 0, factions: [] }, { key: 7, audit: true, state: 'x', witnesses: 1 }] }];
const fname = (f) => `F${f}`;
for (const d of hallData) add('hb.audit', [d], HB.hallAuditLines(d, fname));
const maps = { '1,2': 123456, '3,4': 99, '5,6': -1 };
const townData = [null, { towns: [] }, { towns: [{ map: 123456, px: 1, py: 2, location: 4, by: ['a', 'b'] }, { map: 5, px: 3, py: 4, location: -9, by: [] }, { map: 4294967295, px: 5, py: 6, location: 0 }, { map: 1, px: 7, py: 8, location: 1, by: [null, 'c'] }], more: true, page: 2 },
  { towns: [{ map: 1, px: 7, py: 8, location: 1 }], more: true }, { towns: [{ map: 1, px: 7, py: 8, location: 1 }], more: 'yes', page: 5 }];
for (const d of townData) add('tb.audit', [d], TB.townAuditLines(d, (x, y) => maps[`${x},${y}`]));
add('tb.maps', [], maps);
for (let i = 0; i < 20; i++) {
  const b = Array.from({ length: 15 }, () => ri(0, 255));
  add('nb.rid', [b], NB.mintNoticeRid((buf) => buf.set(b)));
  add('rid.hex8', [b.slice(0, 8)], RT.renownRid((buf) => (buf.set(b.slice(0, 8)), buf)));
  add('rid.hex12', [b.slice(0, 12)], RO.rollRid((buf) => (buf.set(b.slice(0, 12)), buf)));
}
{
  const real = globalThis.crypto.getRandomValues.bind(globalThis.crypto);
  const b = [0, 35, 36, 255, 71, 72, 1, 2, 3, 4, 5, 6, 7, 8, 200];
  globalThis.crypto.getRandomValues = (buf) => (buf.set(b), buf);
  add('wb.rid', [b], WB.mintWritRid());
  globalThis.crypto.getRandomValues = real;
}

// ── Renown's kill credit: a scripted fight ──
for (let i = 0; i < 20; i++) {
  RT._resetRenownKillsForTests();
  const foes = [{ id: 1 }, { id: 2 }, { id: 3, mobileType: 'x', entity: { team: 'PlayerAlly' } }, { id: 4 }];
  const steps = [];
  let now = 0;
  for (let j = 0; j < 30; j++) {
    now += pick([0, 1000, 15000, 30000, 31000, -500]);
    const f = pick(foes), g = pick(foes), r = rnd();
    if (r < 0.4) { RT.renownFoeStruck(f, now); steps.push(['struck', f.id, f.id === 3, now, RT.renownStruckAt(f)]); }
    else if (r < 0.75) steps.push(['died', f.id, false, now, RT.renownFoeDied(f, now)]);
    else if (r < 0.88) { RT.renownFoeCarry(f, g); steps.push(['carry', f.id, g.id, now, RT.renownStruckAt(g)]); }
    else { RT.renownFoeRevived(f); steps.push(['revived', f.id, false, now, RT.renownStruckAt(f)]); }
  }
  add('rt.kills', [steps], null);
}
for (const f of [{}, { streamedLevel: 5 }, { streamedLevel: 0, entity: { level: 7 } }, { entity: { level: 7 }, builtLevel: 3 }, { builtLevel: 3 }, { streamedLevel: null, entity: { level: -2 } }, { streamedLevel: 2.5 }])
  add('rt.level', [f], RT.renownFoeLevel(f));
const answers = [null, {}, { level: 5, order: 'tok', rose: true, credited: 100, xp: 5000, room: 300 }, { level: 0, rose: true }, { level: 5.5, order: '', rose: true }, { level: 7, rose: true, credited: 50 },
  { level: 7, rose: false, credited: 50, max: true }, { credited: 50, repeat: true }, { credited: 50, served: 1 }, { xp: -1, room: 1.5 }, { level: 12, rose: true }];
for (const d of answers) for (const [sent, said] of [[100, null], [100, 5], [100, 6], [40, 12]]) add('rt.answer', [d, sent, said], RT.renownAnswer(d, sent, said));
for (let i = 0; i < 120; i++) {
  const o = { xp: pick([null, 0, 90, 99, 5000, 2318660, 1.5, 1e6]), pending: pick([0, 1, 10, 500, -5, NaN, 5000]), room: pick([null, 0, 10, 1000, 15000]), capped: rnd() < 0.15,
    hourLeftMs: pick([null, undefined, 60000, 60001, 0, NaN, 3600000]) };
  add('rt.soon', [o], RT.renownReportSoon(o));
}
add('rt.consts', [], [RT.RENOWN_ASSIST_MS, RT.RENOWN_BACKOFF_MAX_MS]);

// ── the Roll's stop, the wedding, the staff ──
for (const e of [...RO.ROLL_STOPS, 'other']) add('ro.stop', [e], ((t) => (t === null ? 'silent' : e === 'roll-seed' || e === 'roll-claim' ? 'refusal' : t))(RO.rollStopText(e)));
add('ro.consts', [], [RO.ROLL_STOPS, RO.ROLL_STOPPED_TEXT]);
for (const e of [{}, { racialOverride: { racial: 'vampirism' } }, { racialOverride: { racial: 'vampirism', ended: true } }, { racialOverride: { racial: 'werewolf' } }]) add('ro.vampire', [e], RO.rollVampireOf(e));
for (const w of ['declined', 'busy', 'temple', 'house', 'wed', 'timeout', 'cancelled', 'refused', 'x']) { add('ws.why', [w, 'Ann'], WS.wedWhyText(w, 'Ann')); add('ws.why', [w, 'They'], WS.wedWhyText(w)); add('ws.mine', [w], WS.wedMineText(w)); }
add('ws.consts', [], [WS.WED_ASK_TTL_MS, WS.WED_DONE_WAIT_MS, WS.WED_REASK_MS, WS.WED_INCOMING_MAX]);
const subs = ['abcd', 'efgh', 'ab', 'x'.repeat(41), 'ab$d'];
for (let i = 0; i < 30; i++) {
  const list = Array.from({ length: ri(0, 8) }, () => ({ sub: pick(subs), level: pick(['high', 'medium', 'low', 'none', null]), watch: pick([true, false, 1]), why: pick(['spam', 'w'.repeat(81), 5, undefined]) }));
  const m = { list, dist: pick([50, 100, 350, 75, undefined]), esp: pick([false, true, 0, undefined]), lines: pick([false, undefined, null]) };
  const v = SH.validTags(m);
  add('sh.tags', [m], v && { ...v, flags: [...v.flags] });
}
add('sh.tags', [{}], SH.validTags({}));
add('sh.tags', [{ list: Array.from({ length: 210 }, (_, i) => ({ sub: `s${String(i).padStart(3, '0')}`, level: 'low' })) }],
  ((v) => ({ ...v, flags: [...v.flags] }))(SH.validTags({ list: Array.from({ length: 210 }, (_, i) => ({ sub: `s${String(i).padStart(3, '0')}`, level: 'low' })) })));
add('sh.consts', [], [SH.TAGS_MAX, SH.TAG_WHY_MAX, SH.TAG_LEVELS, SH.NAMEPLATE_DISTS, SH.NAMEPLATE_DIST, SM.STAFF_MAP_SEND_MS, SC.STAFF_POLL_MS, SC.STAFF_TAB]);
for (const r of [0, 70, 71, -1, 1.5, '3', null, 64]) add('sm.region', [r], SM.regionOf(r));
for (const v of ['https://discord.gg/x', 'http://x', 'https://', 'https://a b', 'https://' + 'a'.repeat(192), 'https://' + 'a'.repeat(193), 5, null]) add('sc.invite', [v], SC.inviteOf(v));
add('sc.texts', [], [SC.frozenTitleText(), SC.frozenBodyText(), SC.frozenLiftedText(), SC.frozenChatText(), SC.staffNameText(), SC.frozenReasonText('spam'), SC.frozenReasonText(null), SC.staffInviteText('https://x')]);

// ── the books' fixed words ──
add('mb.texts', [], [MB.MOTHERLODE_TEXT.warn('Ebony', 'Wrothgarian Mountains', 10), MB.MOTHERLODE_TEXT.risen('Ebony', 'Skyrim'), MB.MOTHERLODE_TEXT.watch, MB.MOTHERLODE_TEXT.found, MB.MOTHERLODE_TEXT.full,
  MB.MOTHERLODE_READ_MS, MB.MOTHERLODE_RETRY_MS, MB.MOTHERLODE_WATCH_KEPT, MB.MOTHERLODE_ACT_S, MB.MOTHERLODE_TURN_SPREAD_MS, MB.MOTHERLODE_ME_MS]);
add('pc.consts', [], [PC.PLAY_BEAT_S, PC.PLAY_GRACE_S]);
add('nb.consts', [], [NB.NOTICE_SEEN_KEY, NB.NOTICE_SEEN_MAX, NB.NOTICE_TRIES, NB.NOTICE_RETRY_MS, Object.entries(NB.NOTE_LETTER_START), NB.NOTE_LETTER_LOST, NB.NOTE_USAGE]);
add('wb.consts', [], [WB.WRIT_KEPT_KEY, WB.WRIT_TRIES, WB.WRIT_RETRY_MS, WB.WRIT_ID_MS, WB.WRIT_MOVED, WB.WRIT_KEPT_TEXT]);
add('tb.consts', [], [TB.TOWN_ECON_WATCH_KEY, TB.TOWN_ECON_WATCH_HELD_MAX, TB.TOWN_ECON_CLAIM_EVERY_MS, TB.TOWN_ECON_RETRY_MS, TB.TOWN_ECON_REPORTED_KEY, TB.TOWN_ECON_REPORTED_MAX,
  TB.TOWN_ECON_DONE, TB.TOWN_ECON_STOPS, TB.TOWN_ECON_DUE_LOOK_MS, TB.TOWN_SEA_SEEN_MAX, TB.TOWN_USAGE]);
add('hb.consts', [], [HB.HALL_REPORTED_KEY, HB.HALL_DONE, HB.HALL_REPORTED_MAX, HB.HALL_STOPS, HB.HALL_USAGE]);

console.log('laws_f:', write('laws_f.json'));
