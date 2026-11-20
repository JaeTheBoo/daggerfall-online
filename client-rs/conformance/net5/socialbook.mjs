// The social picture off the real JS (net/social.js SocialState): a scripted session of hub frames on a fake clock - a
// state frame for someone else and then mine (friends, requests both ways, a party of three with peers and a pose past
// the Iliac Bay, invites), presence, party views that keep and drop poses, members' poses, invites over PENDING_MAX
// and lapsed by the relay's `expires` and by INVITE_TTL_MS, notes (party.lapsed sweeping), an error, a block made
// mid-session, a full party - with the picture and every query after each step, and the words ladders at fixed ages.
// crates/dfo-net/tests/net5_social_book.rs drives dfo-net's SocialBook through the same steps.
import { writeFileSync } from 'node:fs';
import { join } from 'node:path';

const row = (acct, name, online, seen, peers) => ({ acct, name, online, seen, peers });
const pose = (px, py, extra = {}) => ({ px, py, in: 0, loc: 'Daggerfall', h: 40, hm: 60, f: 30, fm: 50, m: 10, mm: 20, race: 'breton', gender: 'female', face: 3, ...extra });
const member = (r, p) => (p === undefined ? { ...r } : { ...r, p });
const invite = (party, fromAcct, fromName, at, expires) => ({ party, from: { acct: fromAcct, name: fromName }, members: [{ acct: fromAcct, name: fromName }], at, expires });
const S = (k, rest) => ({ t: 'social', k, ...rest });

export default async function (dir) {
  const { SocialState, lastOnlineText, agoLadder, noteText } = await import('../../../src/net/social.js');
  const { NOTE_CODES, PENDING_MAX } = await import('../../../src/net/wire.js');
  let wall = 1_000_000;
  const social = new SocialState({ now: () => wall, acct: ['aMe', 'uMe'] });
  const events = [];
  social.onNote = (note, text) => events.push({ on: 'note', note: { code: note.code ?? null, acct: note.acct ?? null, name: note.name ?? null }, text });
  social.onError = (m) => events.push({ on: 'error', m });
  social.onInvite = (inv) => events.push({ on: 'invite', invite: inv });

  const me = row('aMe', 'Ada', true, null, ['pMe1']);
  const bob = row('aBob', 'Bob', true, 900_000, ['pBob']);
  const gus = row('aGus', 'Gus', true, null, ['pGus']);
  const state = (acct, extra = {}) =>
    S('state', {
      acct,
      name: 'Ada',
      peers: ['pMe1', 'pMe2'],
      friends: [bob, row('aCy', 'Cy', false, 400_000, []), row('aDee', 'Dee', true, null, ['pDee1', 'pDee2'])],
      in: [row('aEve', 'Eve', false, null, []), row('aMal', 'Mal', false, null, [])],
      out: [row('aFin', 'Fin', false, null, [])],
      party: { id: 'P1', leader: 'aMe', members: [member(me, null), member(bob, pose(10, 20)), member(gus, pose(-40, 1200, { in: 1, loc: 'Mournhold' }))] },
      invites: [invite('P2', 'aHal', 'Hal', 990_000, 1_100_000), invite('P3', 'aMal', 'Mal', 995_000, 1_200_000)],
      ...extra,
    });
  const party = (members, id = 'P1', leader = 'aMe') => S('party', { party: { id, leader, members } });

  const steps = [
    { op: 'offset', ms: 5000 },
    { op: 'frame', f: state('aX') },
    { op: 'frame', f: state('aMe') },
    { op: 'frame', f: { t: 'chat', k: 'state' } },
    { op: 'frame', f: S('presence', { acct: 'aBob', name: 'Bob', online: false, seen: 1_004_000, peers: [] }) },
    { op: 'frame', f: S('presence', { acct: 'aZed', name: 'Zed', online: true, seen: null, peers: ['pZed'] }) },
    { op: 'frame', f: S('presence', { acct: 'aDee', name: 'Dee', online: true, seen: null, peers: ['pDee2'] }) },
    { op: 'frame', f: S('presence', { acct: 'aBob', name: 'Bobby', online: true, seen: 1_004_000, peers: ['pBob', 'pBob2'] }) },
    // a view with no poses: Bob's rides over, Gus's goes (the hub says Gus is away)
    { op: 'frame', f: party([member(me), member(row('aBob', 'Bobby', true, 1_004_000, ['pBob', 'pBob2'])), member({ ...gus, online: false, seen: 1_005_000, peers: [] })]) },
    { op: 'frame', f: party([member(me), member(row('aBob', 'Bobby', true, 1_004_000, ['pBob', 'pBob2'])), member({ ...gus, online: false, seen: 1_005_000, peers: [] })]) },
    { op: 'pose', acct: 'aGus', p: pose(-40, 1200, { in: 2, loc: 'Mournhold', bk: 'b7', cl: 12 }) },
    { op: 'pose', acct: 'aBob', p: pose(11, 21, { h: 25 }) },
    { op: 'pose', acct: 'aZed', p: pose(1, 1) },
    { op: 'pose', acct: 'aBob', p: null },
    { op: 'clock', at: 1_001_000 },
    { op: 'frame', f: S('invite', invite('P1', 'aBob', 'Bob', 1_001_000, 1_121_000)) },
    { op: 'frame', f: S('invite', invite('P4', 'aJo', 'Jo', 1_001_000, 1_036_000)) },
    { op: 'frame', f: S('invite', invite('P5', 'aHal', 'Hal', 1_001_000, 9_999_999_999)) },
  ];
  for (let i = 0; i < PENDING_MAX - 2; i++) {
    steps.push({ op: 'clock', at: 1_001_100 + i * 10 });
    steps.push({ op: 'frame', f: S('invite', invite(`Q${i}`, `aQ${i}`, `Q${i}`, 1_001_000, 1_500_000)) });
  }
  steps.push(
    { op: 'frame', f: S('invite', invite('P4', 'aJo', 'Jo', 1_001_000, 1_036_000)) },
    { op: 'frame', f: S('note', { code: 'party.lapsed', acct: 'aHal', name: 'Hal' }) },
    { op: 'frame', f: S('note', { code: 'party.lapsed', acct: 'aNone', name: 'Nobody' }) },
    { op: 'frame', f: S('note', { code: 'party.kicked', acct: 'aMe', name: 'Ada' }) },
    { op: 'frame', f: S('note', { code: 'friend.requested', acct: null, name: null }) },
    { op: 'frame', f: S('error', { m: 'the party is full' }) },
    { op: 'clock', at: 1_040_000 },
    { op: 'clock', at: 1_130_000 },
    { op: 'block', accts: ['aMal'] },
    { op: 'refilter' },
    { op: 'refilter' },
    { op: 'frame', f: S('invite', invite('P6', 'aMal', 'Mal', 1_130_000, 1_250_000)) },
    { op: 'frame', f: S('note', { code: 'friend.requested', acct: 'aMal', name: 'Mal' }) },
    { op: 'frame', f: state('uMe', { party: null }) },
    { op: 'frame', f: S('invite', invite('P7', 'aBob', 'Bob', 1_130_000, 1_250_000)) },
    // seated into P7: that invite is spent; then a full party
    { op: 'frame', f: party([member(row('aBob', 'Bobby', true, null, ['pBob'])), member(me)], 'P7', 'aBob') },
    { op: 'frame', f: party([member(row('aBob', 'Bobby', true, null, ['pBob'])), member(me)], 'P7', 'aBob') },
    { op: 'frame', f: party([member(me), ...Array.from({ length: 7 }, (_, i) => member(row(`aS${i}`, `S${i}`, i % 2 === 0, 1_000_000 + i, [`pS${i}`])))], 'P8', 'aMe') },
    { op: 'pose', acct: 'aS0', p: pose(-40, 1200) },
    { op: 'frame', f: S('party', { party: null }) },
    { op: 'offset', ms: Number.NaN },
    { op: 'clock', at: 3_000_000_000 },
  );

  const peers = ['pMe1', 'pMe2', 'pBob', 'pBob2', 'pDee1', 'pDee2', 'pGus', 'pS0', 'pS1', 'pZed', 'pNobody', ''];
  const accts = ['aMe', 'aBob', 'aCy', 'aEve', 'aMal', 'aFin', 'aGus', 'aS3', 'aZed', '', null];
  // the panel's inviteState (ui/socialPanel.js createSocialPanel), a closure there: its four lines over the same picture
  const inviteState = (r) => {
    const peer = r.peers?.[0] ?? null;
    if (!r.online || !peer) return { can: false, why: 'offline' };
    const a = social.actionsFor(peer);
    return { can: a.canInvite, why: a.whyNotInvite };
  };
  const picture = () =>
    JSON.parse(
      JSON.stringify({
        acct: social.acct,
        name: social.name,
        peers: social.peers,
        friends: [...social.friends.values()],
        in: social.in,
        out: social.out,
        party: social.party,
        invites: [...social.invites.entries()],
        version: social.version,
        poseVersion: social.poseVersion,
        lastError: social.lastError,
        now: social.now(),
      }),
    );
  const queries = () => ({
    inviteState: [...social.friends.values()].map((r) => [r.acct, inviteState(r)]),
    pendingCount: social.pendingCount(),
    live: social.liveInvites().map((i) => i.party),
    others: social.others().map((m) => m.acct),
    leads: social.leads(),
    seatsFree: social.seatsFree(),
    partyPeers: [...social.partyPeers()],
    peers: peers.map((id) => ({
      id,
      account: social.accountOfPeer(id),
      party: social.isPartyPeer(id),
      friend: social.isFriendPeer(id),
      color: social.colorOf(id),
      css: social.cssColorOf(id),
      actions: social.actionsFor(id),
    })),
    accts: accts.map((a) => ({ a, relation: social.relation(a), seated: social.inMyParty(a) })),
  });

  const out = [];
  for (const s of steps) {
    events.length = 0;
    let r = null;
    if (s.op === 'frame') r = social.apply(s.f);
    else if (s.op === 'pose') r = social.applyParty(s.acct, s.p);
    else if (s.op === 'clock') wall = s.at;
    else if (s.op === 'offset') social.setClockOffset(s.ms);
    else if (s.op === 'block') {
      const blocked = new Set(s.accts);
      social.hears = (a) => !blocked.has(a);
    } else if (s.op === 'refilter') r = social.refilter();
    const pic = picture();
    out.push({ step: s.op === 'offset' ? { op: 'offset', ms: Number.isFinite(s.ms) ? s.ms : null } : s, r, events: JSON.parse(JSON.stringify(events)), picture: pic, q: queries() });
  }

  const ages = [-5000, 0, 59_999, 60_000, 5 * 60_000, 3_600_000 - 1, 3_600_000, 3 * 3_600_000, 86_400_000, 2 * 86_400_000 - 1, 2 * 86_400_000, 13 * 86_400_000, 14 * 86_400_000, 364 * 86_400_000, 365 * 86_400_000];
  const now = 50_000_000_000;
  const words = {
    ago: ages.map((ms) => [ms, agoLadder(ms)]),
    last: [
      ...ages.map((ms) => [false, now - ms, lastOnlineText(false, now - ms, now)]),
      [true, null, lastOnlineText(true, null, now)],
      [false, null, lastOnlineText(false, null, now)],
    ],
    notes: [...NOTE_CODES, 'party.unknown', ''].flatMap((code) => [
      [{ code, acct: 'aMe', name: 'Ada' }, 'aMe', noteText({ code, acct: 'aMe', name: 'Ada' }, 'aMe')],
      [{ code, acct: 'aBob', name: 'Bob' }, 'aMe', noteText({ code, acct: 'aBob', name: 'Bob' }, 'aMe')],
      [{ code, acct: null, name: null }, null, noteText({ code, acct: null, name: null }, null)],
    ]),
  };
  writeFileSync(join(dir, 'socialbook.json'), JSON.stringify({ start: 1_000_000, steps: out, words }));
}
