// The social picture as the windows read it, off the real JS (net/social.js SocialState under ui/socialPanel.js's
// reads): a scripted session of hub frames on a fake clock - a state frame for someone else and then mine (friends,
// requests both ways, a party of three with a pose past the Iliac Bay, invites), presence, party views that keep and
// drop poses, members' poses with effects, invites over PENDING_MAX and lapsed, notes, an error, a block made
// mid-session, a full party. After each step: the panel's rows (inviteState, liveInvites, partyPoseText's fields), the
// party HUD's seats (the flare rule of ui/partyPanel.js paintCard: the health fell since the last paint, online;
// effects through partyFxAbbrev), and each note's tab (net/chat.js partyNoteTab). Also chat.js localLineHeard over
// scene feet near and far. crates/dfo-net/tests/net6_social.rs drives dfo-net's SocialBook through the same steps.
import { writeFileSync } from 'node:fs';
import { join } from 'node:path';

const row = (acct, name, online, seen, peers) => ({ acct, name, online, seen, peers });
const pose = (px, py, extra = {}) => ({ px, py, in: 0, loc: 'Daggerfall', h: 40, hm: 60, f: 30, fm: 50, m: 10, mm: 20, race: 'breton', gender: 'female', face: 3, ...extra });
const member = (r, p) => (p === undefined ? { ...r } : { ...r, p });
const invite = (party, fromAcct, fromName, at, expires) => ({ party, from: { acct: fromAcct, name: fromName }, members: [{ acct: fromAcct, name: fromName }], at, expires });
const S = (k, rest) => ({ t: 'social', k, ...rest });

export default async function (dir) {
  const { SocialState } = await import('../../../src/net/social.js');
  const { PENDING_MAX, validSocialFrame } = await import('../../../src/net/wire.js');
  const { partyNoteTab, localLineHeard } = await import('../../../src/net/chat.js');
  const { partyFxAbbrev } = await import('../../../src/net/partyBuffs.js');
  let wall = 1_000_000;
  const social = new SocialState({ now: () => wall, acct: ['aMe_x', 'uMe_x'] });
  const events = [];
  social.onNote = (note, text) => { if (text) events.push([partyNoteTab(note, social, 'world'), text]); };
  social.onError = (m) => events.push(['world', `Social: ${m}`]);

  const me = row('aMe_x', 'Ada', true, null, ['pMe1']);
  const bob = row('aBob', 'Bob', true, 900_000, ['pBob']);
  const gus = row('aGus', 'Gus', true, null, ['pGus']);
  const state = (acct, extra = {}) =>
    S('state', {
      acct,
      name: 'Ada',
      peers: ['pMe1', 'pMe2'],
      friends: [bob, row('aCy_x', 'Cy', false, 400_000, []), row('aDee', 'Dee', true, null, ['pDee1', 'pDee2'])],
      in: [{ ...row('aEve', 'Eve', false, null, []), at: 950_000 }, { ...row('aMal', 'Mal', false, null, []), at: 960_000 }],
      out: [{ ...row('aFin', 'Fin', false, null, []), at: 970_000 }],
      party: { id: 'P1_x', leader: 'aMe_x', members: [member(me, null), member(bob, pose(10, 20)), member(gus, pose(-40, 1200, { in: 1, loc: 'Mournhold' }))] },
      invites: [invite('P2_x', 'aHal', 'Hal', 990_000, 1_100_000), invite('P3_x', 'aMal', 'Mal', 995_000, 1_200_000)],
      ...extra,
    });
  const party = (members, id = 'P1_x', leader = 'aMe_x') => S('party', { party: { id, leader, members } });

  const steps = [
    { op: 'offset', ms: 5000 },
    { op: 'frame', f: state('aX_x') },
    { op: 'frame', f: state('aMe_x') },
    { op: 'frame', f: { t: 'chat', k: 'state' } },
    { op: 'frame', f: S('presence', { acct: 'aBob', name: 'Bob', online: false, seen: 1_004_000, peers: [] }) },
    { op: 'frame', f: S('presence', { acct: 'aZed', name: 'Zed', online: true, seen: null, peers: ['pZed'] }) },
    { op: 'frame', f: S('presence', { acct: 'aDee', name: 'Dee', online: true, seen: null, peers: ['pDee2'] }) },
    { op: 'frame', f: S('presence', { acct: 'aBob', name: 'Bobby', online: true, seen: 1_004_000, peers: ['pBob', 'pBob2'] }) },
    // a view with no poses: Bob's rides over, Gus's goes (the hub says Gus is away)
    { op: 'frame', f: party([member(me), member(row('aBob', 'Bobby', true, 1_004_000, ['pBob', 'pBob2'])), member({ ...gus, online: false, seen: 1_005_000, peers: [] })]) },
    { op: 'frame', f: party([member(me), member(row('aBob', 'Bobby', true, 1_004_000, ['pBob', 'pBob2'])), member({ ...gus, online: false, seen: 1_005_000, peers: [] })]) },
    { op: 'pose', acct: 'aGus', p: pose(-40, 1200, { in: 2, loc: 'Mournhold', bk: 'b7', cl: 12 }) },
    { op: 'pose', acct: 'aBob', p: pose(11, 21, { h: 25, fx: [{ i: 3, r: 12, n: 'Fortify Strength' }, { i: 0, r: 4, n: 'Regenerate' }, { i: 9, r: 2, n: '', d: 1 }] }) },
    { op: 'pose', acct: 'aBob', p: pose(11, 21, { h: 31, cl: 12 }) },
    { op: 'pose', acct: 'aBob', p: pose(11, 21, { h: 30 }) },
    { op: 'pose', acct: 'aZed', p: pose(1, 1) },
    { op: 'pose', acct: 'aBob', p: null },
    { op: 'clock', at: 1_001_000 },
    { op: 'frame', f: S('invite', invite('P1_x', 'aBob', 'Bob', 1_001_000, 1_121_000)) },
    { op: 'frame', f: S('invite', invite('P4_x', 'aJo_x', 'Jo', 1_001_000, 1_036_000)) },
    { op: 'frame', f: S('invite', invite('P5_x', 'aHal', 'Hal', 1_001_000, 9_999_999_999)) },
  ];
  for (let i = 0; i < PENDING_MAX - 2; i++) {
    steps.push({ op: 'clock', at: 1_001_100 + i * 10 });
    steps.push({ op: 'frame', f: S('invite', invite(`pq${i}_x`, `aQ${i}_x`, `Q${i}`, 1_001_000, 1_500_000)) });
  }
  steps.push(
    { op: 'frame', f: S('invite', invite('P4_x', 'aJo_x', 'Jo', 1_001_000, 1_036_000)) },
    { op: 'frame', f: S('note', { code: 'party.lapsed', acct: 'aHal', name: 'Hal' }) },
    { op: 'frame', f: S('note', { code: 'party.lapsed', acct: 'aNone', name: 'Nobody' }) },
    { op: 'frame', f: S('note', { code: 'party.kicked', acct: 'aMe_x', name: 'Ada' }) },
    { op: 'frame', f: S('note', { code: 'friend.requested', acct: null, name: null }) },
    { op: 'frame', f: S('error', { m: 'the party is full' }) },
    { op: 'clock', at: 1_040_000 },
    { op: 'clock', at: 1_130_000 },
    { op: 'block', accts: ['aMal'] },
    { op: 'refilter' },
    { op: 'refilter' },
    { op: 'frame', f: S('invite', invite('P6_x', 'aMal', 'Mal', 1_130_000, 1_250_000)) },
    { op: 'frame', f: S('note', { code: 'friend.requested', acct: 'aMal', name: 'Mal' }) },
    { op: 'frame', f: state('uMe_x', { party: null }) },
    { op: 'frame', f: S('invite', invite('P7_x', 'aBob', 'Bob', 1_130_000, 1_250_000)) },
    // seated into P7: that invite is spent; then a full party
    { op: 'frame', f: party([member(row('aBob', 'Bobby', true, null, ['pBob'])), member(me)], 'P7_x', 'aBob') },
    { op: 'frame', f: party([member(row('aBob', 'Bobby', true, null, ['pBob'])), member(me)], 'P7_x', 'aBob') },
    { op: 'frame', f: party([member(me), ...Array.from({ length: 7 }, (_, i) => member(row(`aS${i}_x`, `S${i}`, i % 2 === 0, 1_000_000 + i, [`pS${i}_x`])))], 'P8_x', 'aMe_x') },
    { op: 'pose', acct: 'aS0_x', p: pose(-40, 1200) },
    { op: 'frame', f: S('party', { party: null }) },
    { op: 'offset', ms: Number.NaN },
    { op: 'clock', at: 3_000_000_000 },
  );

  const lastH = new Map();
  const view = () => {
    const now = social.now();
    const others = social.others();
    const hud = others.map((m) => {
      const p = m.p ?? null;
      const h = p && Number.isFinite(Number(p.h)) ? Number(p.h) : null;
      const was = lastH.has(m.acct) ? lastH.get(m.acct) : null;
      const hit = h != null && was != null && h < was && !!m.online;
      lastH.set(m.acct, h);
      const fx = m.online && Array.isArray(p?.fx) ? p.fx.map((e) => [partyFxAbbrev(e.n), e.r, !!e.d]) : [];
      return { acct: m.acct, name: m.name, online: m.online, seen: m.seen ?? null, posed: !!p, hit, fx };
    });
    const inviteState = (r) => {
      const peer = r.peers?.[0] ?? null;
      if (!r.online || !peer) return [false, 'offline'];
      const a = social.actionsFor(peer);
      return [a.canInvite, a.whyNotInvite ?? ''];
    };
    const p = social.party;
    return JSON.parse(JSON.stringify({
      now,
      me: social.acct ?? '',
      in: social.in.map((r) => [r.acct, r.name]),
      out: social.out.map((r) => [r.acct, r.name]),
      friends: [...social.friends.values()].map((r) => [r.acct, r.name, r.online, r.seen ?? null, inviteState(r)]),
      party: p ? { leader: p.leader, members: p.members.map((m) => [m.acct, m.name, m.online, m.p ? [Math.round(m.p.h ?? 0), Math.round(m.p.hm ?? 0), typeof m.p.loc === 'string' ? m.p.loc.trim() : '', Number.isInteger(m.p.cl) ? m.p.cl : null] : null]) } : null,
      leads: social.leads(),
      invites: social.liveInvites().map((i) => [i.party, i.from.name, i.members.map((m) => m.name), i.expires]),
      error: social.lastError ?? '',
      size: p ? p.members.length : 0,
      hud,
    }));
  };

  const out = [];
  for (const s of steps) {
    events.length = 0;
    // the wire's door projects a hub frame before the book sees it (online.js onSocial, the relay session's frames.rs)
    if (s.op === 'frame') {
      s.f = validSocialFrame(s.f);
      if (s.f) social.apply(structuredClone(s.f));   // the book keeps rows it is handed and edits them later
    }
    else if (s.op === 'pose') social.applyParty(s.acct, structuredClone(s.p));
    else if (s.op === 'clock') wall = s.at;
    else if (s.op === 'offset') social.setClockOffset(s.ms);
    else if (s.op === 'block') {
      const blocked = new Set(s.accts);
      social.hears = (a) => !blocked.has(a);
    } else if (s.op === 'refilter') social.refilter();
    out.push({ step: s.op === 'offset' ? { op: 'offset', ms: Number.isFinite(s.ms) ? s.ms : null } : s, lines: [...events], view: view() });
  }

  // localLineHeard: mine always; another's only from a body placed within CHAT_SAY_RANGE on the ground plane
  // p5_x stands exactly CHAT_SAY_RANGE (60) away; p6_x's feet are NaN (written 'NaN': JSON has no NaN)
  const near = [{ id: 'p1_x', feet: [100, 0, 100] }, { id: 'p2_x', feet: [100, 50, 159.9] }, { id: 'p3_x', feet: [161, 0, 100] }, { id: 'p4_x', feet: [1.65e6, 0, -2.2e5] }, { id: 'p5_x', feet: [160, 0, 100] }, { id: 'p6_x', feet: [NaN, 0, 100] }];
  const heres = [[100, 0, 100], [1.65e6 + 30, 9, -2.2e5 - 50], null];
  const lines = [{ id: 'p1_x', text: 'hi' }, { id: 'p2_x' }, { id: 'p3_x' }, { id: 'p4_x' }, { id: 'p9_x' }, { id: 'p9_x', mine: true }, { mine: 1, id: 'p1_x' }, {}, { id: 'p5_x' }, { id: 'p6_x' }];
  const heard = [];
  for (const here of heres) for (const line of lines) heard.push([line, here, localLineHeard(line, near, here)]);
  writeFileSync(join(dir, 'social.json'), JSON.stringify({ start: 1_000_000, steps: out, near: near.map((n) => [n.id, n.feet.map((v) => (Number.isNaN(v) ? 'NaN' : v))]), heard }));
}
