// The relay's spawn grant, honoured where a page asks the server to stand a foe with a mark (restEncounters.js
// stand). A body's loot is rolled by its foe's marks, so a page that names its own marks names its own loot. The
// relay rolls an elite's and a champion's mark and signs them (src/net/grantLaw.js); here the ask's grant is read
// with the relay's public key and the rule in src/net/standGrant.js. GS_GRANTS is `off`, `log` or `on`.
import { createPublicKey, verify } from 'node:crypto';
import { grantBytes } from '../../src/net/grantLaw.js';
import { standGrantRefusal, standMark } from '../../src/net/standGrant.js';

/** GS_GRANTS: `off` asks no ask for a grant; `log` refuses nothing and says what `on` would refuse; `on` refuses. */
export const SPAWN_GRANT_MODES = Object.freeze(['off', 'log', 'on']);
/** The signatures a room remembers the verdict of, and the members it remembers stood. Past each, the oldest goes. */
export const SPAWN_VERDICTS_MAX = 512;
export const SPAWN_MEMBERS_MAX = 4096;

/** What each reason says in a log line. */
const SAID = Object.freeze({
  none: 'its ask carries no grant',
  unsigned: 'the relay did not sign its grant',
  owner: "its grant is another account's",
  room: 'its grant is for another room',
  expired: 'its grant ran out',
  member: 'its grant has no such member',
  marks: 'its grant rolled no such mark',
  spent: 'its member of the grant stood already',
});

/**
 * GS_SPAWN_KEY as a key: the public half of the relay's receipt key, 32 bytes as base64url, as the account service
 * serves it. Null for anything else. @param {unknown} raw
 */
export function spawnKeyOf(raw) {
  if (typeof raw !== 'string' || !/^[A-Za-z0-9_-]{43}$/.test(raw)) return null;
  try {
    return createPublicKey({ key: { kty: 'OKP', crv: 'Ed25519', x: raw }, format: 'jwk' });
  } catch {
    return null;
  }
}

/**
 * GS_GRANTS and GS_SPAWN_KEY as a room's setting, `{ mode, key }`. Unset is `off`, and another word stops the
 * start. With no key to read a grant by, `log` and `on` are `off` and say so: a server that could read no grant
 * would otherwise refuse every marked foe.
 * @param {unknown} raw @param {unknown} key @param {(line: string) => void} [log]
 * @returns {{ mode: string, key: string|null }}
 */
export function spawnGrantsFromEnv(raw, key, log = () => {}) {
  if (raw == null || raw === '' || raw === 'off') return { mode: 'off', key: null };
  if (typeof raw !== 'string' || !SPAWN_GRANT_MODES.includes(raw)) throw new Error(`GS_GRANTS must be one of ${SPAWN_GRANT_MODES.join(', ')}: ${raw}`);
  if (typeof key === 'string' && spawnKeyOf(key)) return { mode: raw, key };
  log(`GS_GRANTS=${raw}, but GS_SPAWN_KEY is not the relay's public key: spawn grants are off`);
  return { mode: 'off', key: null };
}

/** The ask as a log line names it: its mark, its species and the grant it showed. @param {any} ask */
const named = (ask) => {
  const g = ask.grant;
  const mark = standMark(ask);
  return `${mark === 'elite' ? 'an' : 'a'} ${mark} of species ${ask.t} on ${g ? `member ${g.i} of a ${g.gr.k} grant` : 'no grant'}`;
};

/**
 * A room's gate on the marks an ask names. `refusal` answers a stand's `{ refused }` under `on`, and null otherwise;
 * each reason is logged once a seat and counted for its leave line (`summary`). `stood` hears the foe an ask built.
 * @param {{ mode?: string, key?: string|null, log?: (line: string) => void, wallMs?: () => number }} [o]
 */
export function createSpawnGate({ mode = 'off', key = null, log = () => {}, wallMs = Date.now } = {}) {
  const pub = mode === 'off' ? null : spawnKeyOf(key);
  const live = pub && SPAWN_GRANT_MODES.includes(mode) ? mode : 'off';
  /** A grant's bytes and signature, to whether the relay signed them. @type {Map<string, boolean>} */
  const verdicts = new Map();
  /** Each member an ask stood on: the ask's number, the foe built for it, and whether that foe died. @type {Map<string, { n: number, foe: any, dead: boolean }>} */
  const members = new Map();
  /** Each seat's count of asks with no good grant, by reason. @type {WeakMap<object, Map<string, number>>} */
  const counts = new WeakMap();

  const signed = (/** @type {any} */ gr) => {
    const text = grantBytes(gr);
    const k = `${text}|${gr.sg}`;
    const known = verdicts.get(k);
    if (known !== undefined) return known;
    let ok = false;
    try {
      const sig = Buffer.from(gr.sg, 'base64url');
      ok = sig.length === 64 && verify(null, Buffer.from(text), /** @type {any} */ (pub), sig);
    } catch {
      ok = false;
    }
    if (verdicts.size >= SPAWN_VERDICTS_MAX) verdicts.delete(verdicts.keys().next().value);
    verdicts.set(k, ok);
    return ok;
  };

  /** A member stands one foe: a second ask's number is refused, and so is the first's once its foe has died. */
  const spent = (/** @type {any} */ seat, /** @type {any} */ ask) => {
    const { gr, i } = ask.grant;
    const k = `${seat.account}|${gr.s}|${i}`;
    const was = members.get(k);
    if (was?.foe?.dead) Object.assign(was, { dead: true, foe: null });
    if (was && (was.n !== ask.n || was.dead)) return true;
    const rec = was ?? { n: ask.n, foe: null, dead: false };
    members.delete(k);
    members.set(k, rec);
    if (members.size > SPAWN_MEMBERS_MAX) members.delete(members.keys().next().value);
    ask.member = rec;
    return false;
  };

  const judged = (/** @type {any} */ rest, /** @type {any} */ seat, /** @type {any} */ ask) => {
    const room = seat.roomKey ?? rest.room.key;
    const why = standGrantRefusal(ask, { account: seat.account, rid: seat.rid, room, nowMs: wallMs(), signed });
    if (why || !standMark(ask)) return why;
    return spent(seat, ask) ? 'spent' : null;
  };

  return {
    mode: live,
    /** @param {any} rest the room's encounters @param {any} seat @param {any} ask */
    refusal(rest, seat, ask) {
      if (live === 'off') return null;
      const why = judged(rest, seat, ask);
      if (!why) return null;
      const mine = counts.get(seat) ?? new Map();
      counts.set(seat, mine);
      mine.set(why, (mine.get(why) ?? 0) + 1);
      const refuse = live === 'on';
      if (mine.get(why) === 1) log(`spawn grant: ${seat.name ?? '?'} in ${seat.roomKey ?? rest.room.key} asked for ${named(ask)}: ${SAID[why]}, ${refuse ? 'refused' : 'which GS_GRANTS=on refuses'}`);
      if (!refuse) return null;
      rest.refused++;
      return { refused: `no grant for its mark: ${why}` };
    },
    /** The foe an ask's member was built as, once it stands. @param {any} ask @param {Promise<any>|undefined} built */
    stood(ask, built) {
      const rec = ask?.member;
      if (rec && built) built.then((f) => f && Object.assign(rec, { foe: f }), () => {});
    },
    /** A seat's asks with no good grant, for its leave line. @param {any} seat */
    summary(seat) {
      const mine = counts.get(seat);
      if (!mine?.size) return '';
      const all = [...mine].map(([why, n]) => `${n} ${why}`).join(', ');
      return `, marked foes ${live === 'on' ? 'refused for' : 'with'} no good grant: ${all}`;
    },
  };
}
