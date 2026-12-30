// @ts-check
// The bridge between a big boss's room on the relay and the game server. The relay holds the fight but no character
// sheet, so it cannot roll a blow; the game server folds the character's own record and can. So the room asks it for
// each blow's roll on the striker's sheet against the boss's stand-in, and lands that number. The boss's blows the
// room's count judged go the other way: off the game server's count of the character, whose death is the fight's.
// Pure, and it imports nothing, so the wire reads it and the worker's graph stays flat.

/** A character's id, a record's revision and a book's size, as identityToken.js, charHome.js and gsWire.js hold them. */
const REALM_CHARACTER_RE = /^r[0-9a-f]{20}$/;
const GS_REC_REV_RE = /^[a-f0-9]{32}$/;
const GS_BOOK_MAX = 1024;

/** The setting's modes, in the order they trust the page less. */
export const BOSS_BLOWS_MODES = Object.freeze(['page', 'log', 'server']);
/** A setting's mode, `page` for anything else. @param {unknown} raw */
export const bossBlowsModeOf = (raw) => (BOSS_BLOWS_MODES.includes(/** @type {any} */ (raw)) ? /** @type {'page'|'log'|'server'} */ (raw) : 'page');

/** The game server's door for a room's asks, beside the judge's (game-server/src/actJudge.js), behind its key. */
export const BOSS_PATH = '/v1/boss';
/** How long a room waits on one ask before it is no answer: the blows in it land nothing. */
export const BOSS_WAIT_MS = 1500;
/** The most a body may carry: a few characters' saves, the rest small. */
export const BOSS_BODY_MAX = 4 * 1024 * 1024;
/** The most blows, hurts and saves one ask carries. */
export const BOSS_BLOWS_MAX = 256;
export const BOSS_HURTS_MAX = 256;
export const BOSS_SAVES_MAX = 8;
/** The most one blow may land, as the gate's wire bounds a page's number. */
export const BOSS_DMG_MAX = 100_000;

/** A blow's kind, as the gate's brain names them (net/gate/gateBrain.js HIT_KINDS); `Gun` a ship's balls on the sea
 *  serpent, named as the sea's law names a volley (systems/naval/seaFight.js seaShot). */
export const BOSS_KINDS = Object.freeze({ Melee: 0, Shaft: 1, Spell: 2, Gun: 3 });
/** The most volleys one gun blow names, the most balls a volley, and the bounds of its sides, loads and stars. */
export const BOSS_GUN_VOLLEYS_MAX = 8;
export const BOSS_GUN_BALLS_MAX = 64;
const GUN_SIDES = 4;
const GUN_LOADS = 8;
const GUN_STAR_MAX = 100;

/**
 * The bodies a blow can be rolled against, by the stand-in the page rolls it on (world/gate/gateBoss.js). The court:
 * its Warden (`b`), a crystal (`x`), one of his host (`a`, by its mobile). The Shattered Hour: the Brass Remnant
 * (`r`), an Echo (`e`) and a Heart (`h`), each by its number (`m`). The Dwarven Dragon (`d`). The Sky Ketch: the Tonal
 * Warden (`w`), a fork (`f`, by its number), a construct (`k`, by its kind). A Delve's piece (`p`: 0 a Wellsprings
 * source, 1 a seal). A siege's own fighter (`n`: 1 a town guard, 2 a rebel, 3 the Rebel Captain). The sea serpent
 * (`s`), by a hand's shaft or spell. An Elite Breach: a lord (`l`), an add (`g`, by its mobile), an object (`o`).
 */
export const BOSS_BODIES = Object.freeze(['b', 'x', 'a', 'r', 'e', 'h', 'd', 'w', 'f', 'k', 'p', 'n', 's', 'l', 'g', 'o']);
/** The highest mobile an add of a breach's legion wears on the wire. */
export const BOSS_MOBILE_MAX = 4095;
const BOSS_ID_RE = /^[a-z][a-z0-9]{0,23}$/;
const SUB_RE = /^[\x21-\x7e]{1,128}$/;

const intIn = (/** @type {unknown} */ n, /** @type {number} */ lo, /** @type {number} */ hi) => Number.isSafeInteger(n) && /** @type {number} */ (n) >= lo && /** @type {number} */ (n) <= hi;
const share = (/** @type {unknown} */ n) => typeof n === 'number' && Number.isFinite(n) && n > 0 && n <= 1;

/** The highest number a fight gives one body of many (a host's, a construct's, a Reckoning's or a song's). */
export const BOSS_BODY_ID_MAX = 0x7fffffff;

/**
 * The body a blow is rolled against: `{ k, b, m?, ap?, i? }`, `k` one of BOSS_BODIES, `b` the boss's id (gate law's
 * GATE_BOSSES), and for one of his host its kind `m` and the night's aspect `ap` (world/gate/gateBoss.js hostLookOf).
 * `i` names the one body of several that share a stand-in (a host's, a construct's, the Reckoning or song a crystal,
 * Heart or fork belongs to), so a lasting harm laid on one never ticks on another. Null when malformed. @param {any} t
 */
export function readBossBody(t) {
  if (!t || typeof t !== 'object' || !BOSS_BODIES.includes(t.k) || typeof t.b !== 'string' || !BOSS_ID_RE.test(t.b)) return null;
  if (t.i !== undefined && !intIn(t.i, 0, BOSS_BODY_ID_MAX)) return null;
  const i = t.i === undefined ? {} : { i: t.i };
  if (t.k === 'a') return intIn(t.m, 0, 63) && typeof t.ap === 'string' && BOSS_ID_RE.test(t.ap) ? { k: 'a', b: t.b, m: t.m, ap: t.ap, ...i } : null;
  if (t.k === 'e' || t.k === 'h' || t.k === 'f' || t.k === 'k') return intIn(t.m, 0, 63) ? { k: t.k, b: t.b, m: t.m, ...i } : null;
  if (t.k === 'p') return intIn(t.m, 0, 1) ? { k: 'p', b: t.b, m: t.m, ...i } : null;
  if (t.k === 'n') return intIn(t.m, 1, 3) ? { k: 'n', b: t.b, m: t.m, ...i } : null;
  if (t.k === 'l' || t.k === 'g') return intIn(t.m, 0, t.k === 'l' ? 63 : BOSS_MOBILE_MAX) ? { k: t.k, b: t.b, m: t.m, ...i } : null;
  if (t.k === 'x' && t.m !== undefined) return intIn(t.m, 0, 63) ? { k: 'x', b: t.b, m: t.m, ...i } : null;
  return { k: t.k, b: t.b, ...i };
}

/**
 * A page's spell on a boss, as its gate frame names it (`sp`): its place in the book and the spell's key (net/gsWire.js
 * spellKey), the way a cast at a held foe names it. Null when malformed. @param {unknown} sp
 */
export const readBossSpell = (sp) =>
  Array.isArray(sp) && sp.length === 2 && intIn(sp[0], 0, GS_BOOK_MAX - 1) && intIn(sp[1], 0, 0xffffffff) ? [sp[0], sp[1]] : null;

/** The ways a swing strikes, as net/gsWire.js GS_SWING_WAYS numbers them, and a technique's press and id, as its
 *  readGsSwingTerms bounds them. */
export const BOSS_SWING_WAYS = 6;
export const BOSS_PRESS_MAX = 0xffff;
const TECHNIQUE_ID_MAX = 32;
/** A piece's id and place, and a stock spell's index, as gsWire.js bounds an item's cast (`it`). */
const ITEM_ID_RE = /^[0-9a-f]{16}$/;
const PACK_MAX = 0xffff;
const SPELL_INDEX_MAX = 4096;

/** An item's cast as a blow names it: the piece by its id `u` or its place `p`, and its spell's index `s`. @param {any} it */
function readBossItem(it) {
  if (!it || typeof it !== 'object' || !intIn(it.s, 0, SPELL_INDEX_MAX - 1) || (it.u == null) === (it.p == null)) return null;
  if (it.u != null) return typeof it.u === 'string' && ITEM_ID_RE.test(it.u) ? { u: it.u, s: it.s } : null;
  return intIn(it.p, 0, PACK_MAX - 1) ? { p: it.p, s: it.s } : null;
}

/**
 * What a blow of kind `r` says of itself beside its number, as the gate's wire and the game server read it alike. A
 * swing: its way `sw`, the off hand of a pair `oh` 1, a technique `tc` with its press `tu`, the piece it struck with
 * (readBossHand), and `sm` 1 from its striker's own smoke. A spell: its name in the book `sp`, an item's cast `it`, or `rd` 1, a round of the lasting harm
 * its earlier casts laid on that body; one at most. A shaft names its bow's technique `tc`, press `tu` and smoke `sm` alone. A
 * gun names its volleys and stars (readBossGuns). Answers the terms read, `{}` for none, or null for a malformed one.
 * @param {any} m @param {number} r
 */
export function readBossTerms(m, r) {
  if (!m || typeof m !== 'object') return null;
  const hand = readBossHand(m);
  if (hand === null || (hand && r !== BOSS_KINDS.Melee)) return null;
  const terms = readTerms(m, r);
  return terms && hand ? { ...terms, ...hand } : terms;
}

/** The highest weapon template and material a swing's hand names, here and in a game server's frames (gsHand.js). */
export const HAND_TEMPLATE_MAX = 1000;
export const HAND_MATERIAL_MAX = 15;

/**
 * The piece a swing struck with, as the page holds it at the blow (gsHand.js hitHand): `hw` its `[template, material]`
 * and `hu` its id, or `hb` 1 the bare hand. Undefined where it names none, null where malformed. @param {any} m
 */
function readBossHand(m) {
  if (m.hw == null && m.hu == null && m.hb == null) return undefined;
  if (m.hb != null) return m.hb === 1 && m.hw == null && m.hu == null ? { hb: 1 } : null;
  const w = m.hw;
  if (!Array.isArray(w) || w.length !== 2 || !intIn(w[0], 0, HAND_TEMPLATE_MAX) || !intIn(w[1], 0, HAND_MATERIAL_MAX)) return null;
  if (m.hu != null && !(typeof m.hu === 'string' && ITEM_ID_RE.test(m.hu))) return null;
  return m.hu != null ? { hw: [w[0], w[1]], hu: m.hu } : { hw: [w[0], w[1]] };
}

/**
 * A gun blow's balls: `gn` each volley as `[ship, side, load, volley, balls]` (the record's ship by its number, the
 * side's place in the sea's sides, the load's in its shot order), `gp` the page's harm, grape, chain and heated stars.
 * Null when malformed. @param {any} m @returns {any}
 */
function readBossGuns(m) {
  const gn = m.gn, gp = m.gp;
  if (!Array.isArray(gn) || gn.length < 1 || gn.length > BOSS_GUN_VOLLEYS_MAX || !Array.isArray(gp) || gp.length !== 4) return null;
  const volley = (/** @type {any} */ g) => Array.isArray(g) && g.length === 5 && intIn(g[0], 0, Number.MAX_SAFE_INTEGER) && intIn(g[1], 0, GUN_SIDES - 1) && intIn(g[2], 0, GUN_LOADS - 1) && intIn(g[3], 0, 0xffffffff) && intIn(g[4], 1, BOSS_GUN_BALLS_MAX);
  if (!gn.every(volley) || !gp.every((x) => typeof x === 'number' && Number.isFinite(x) && Math.abs(x) <= GUN_STAR_MAX)) return null;
  return { gn: gn.map((g) => [...g]), gp: [...gp] };
}

/** readBossTerms' terms beside the hand. @param {any} m @param {number} r */
function readTerms(m, r) {
  const swing = m.sw != null || m.oh != null || m.tc != null || m.tu != null || m.sm != null;
  const spell = [m.sp, m.it, m.rd].filter((x) => x != null).length;
  const gun = m.gn != null || m.gp != null;
  if (r === BOSS_KINDS.Gun) return swing || spell ? null : readBossGuns(m);
  if (gun) return null;
  if (r === BOSS_KINDS.Spell) {
    if (swing || spell > 1) return null;
    if (!spell) return {};
    if (m.rd != null) return m.rd === 1 ? { rd: 1 } : null;
    if (m.it != null) {
      const it = readBossItem(m.it);
      return it ? { it } : null;
    }
    const sp = readBossSpell(m.sp);
    return sp ? { sp } : null;
  }
  if (spell) return null;
  if (!swing) return {};
  // a shaft names its bow's technique, press and smoke alone: no way, no hand
  if (r !== BOSS_KINDS.Melee && !(r === BOSS_KINDS.Shaft && m.sw == null && m.oh == null)) return null;
  if (m.sw != null && !intIn(m.sw, 0, BOSS_SWING_WAYS - 1)) return null;
  if (m.oh != null && m.oh !== 1) return null;
  if (m.sm != null && m.sm !== 1) return null;
  if (m.tc != null && !(typeof m.tc === 'string' && m.tc.length > 0 && m.tc.length <= TECHNIQUE_ID_MAX)) return null;
  if (m.tu != null && !(m.tc != null && intIn(m.tu, 1, BOSS_PRESS_MAX))) return null;
  return { ...(m.sw != null ? { sw: m.sw } : {}), ...(m.oh === 1 ? { oh: 1 } : {}), ...(m.tc != null ? { tc: m.tc } : {}), ...(m.tu != null ? { tu: m.tu } : {}), ...(m.sm === 1 ? { sm: 1 } : {}) };
}

/**
 * A body's share of its health as its room holds it, for a blow's `hs`: `hp` of `max`, `{}` where it is whole or
 * unknown, so a power that reads a wound reads the room's body and not a whole stand-in. @param {unknown} hp
 * @param {unknown} max @returns {{ hs?: number }}
 */
export function bodyShareOf(hp, max) {
  if (typeof hp !== 'number' || typeof max !== 'number' || !Number.isFinite(hp) || !(max > 0)) return {};
  const s = Math.max(0, Math.min(1, hp / max));
  return s < 1 ? { hs: Math.round(s * 10_000) / 10_000 } : {};
}

/** The highest Renown a blow names: the most a token signs (net/identityToken.js RENOWN_MAX). */
export const BOSS_RENOWN_MAX = 50;
const renownOk = (/** @type {unknown} */ lv) => intIn(lv, 1, BOSS_RENOWN_MAX);
/**
 * A striker's Renown for a blow's `lv`, as its token signed it to the room, `{}` where it signed none: the record's
 * sigils and sets wake at it, as on its page. @param {unknown} lv @returns {{ lv?: number }}
 */
export const strikerRenown = (lv) => (renownOk(lv) ? { lv: /** @type {number} */ (lv) } : {});

/**
 * One blow the room asks the roll of: `q` the room's own number for it, `s` the account, `ci` the realm character,
 * `r` its kind, `t` the body, `at` the room's clock, `bk` 1 a blow on the body's back, `hs` the body's share of its
 * health (bodyShareOf), `lv` the striker's Renown (strikerRenown), and its terms (readBossTerms). A spell names itself;
 * a swing or a shaft may name nothing.
 * @param {any} b
 */
function readBlow(b) {
  if (!b || typeof b !== 'object' || !intIn(b.q, 0, 0x7fffffff) || typeof b.s !== 'string' || !SUB_RE.test(b.s)) return null;
  if (typeof b.ci !== 'string' || !REALM_CHARACTER_RE.test(b.ci) || !intIn(b.r, 0, BOSS_KINDS.Gun) || !intIn(b.at, 0, Number.MAX_SAFE_INTEGER)) return null;
  const t = readBossBody(b.t);
  if (!t || (b.bk != null && b.bk !== 1)) return null;
  if (b.hs != null && !(typeof b.hs === 'number' && Number.isFinite(b.hs) && b.hs >= 0 && b.hs < 1)) return null;
  if (b.lv != null && !renownOk(b.lv)) return null;
  const terms = readBossTerms(b, b.r);
  if (!terms || (b.r === BOSS_KINDS.Spell && !terms.sp && !terms.it && !terms.rd)) return null;
  return { q: b.q, s: b.s, ci: b.ci, r: b.r, t, at: b.at, ...(b.bk === 1 ? { bk: 1 } : {}), ...(b.hs != null ? { hs: b.hs } : {}), ...strikerRenown(b.lv), ...terms };
}

/**
 * A change to a character's count the room's referee judged: `h` a share of the whole off it (a boss's blow), or with
 * `m` 1 a share back (a mend the room believed), or with `l` 1 a new life in the fight. @param {any} h
 */
function readHurt(h) {
  if (!h || typeof h !== 'object' || typeof h.s !== 'string' || !SUB_RE.test(h.s) || typeof h.ci !== 'string' || !REALM_CHARACTER_RE.test(h.ci)) return null;
  if (h.l === 1) return { s: h.s, ci: h.ci, l: 1 };
  if (!share(h.h) || (h.m != null && h.m !== 1)) return null;
  return { s: h.s, ci: h.ci, h: h.h, ...(h.m === 1 ? { m: 1 } : {}) };
}

/** A save the room hands on from the character's home (its revision, its text and its sky), for the server to fold. @param {any} v */
function readSave(v) {
  if (!v || typeof v !== 'object' || typeof v.ci !== 'string' || !REALM_CHARACTER_RE.test(v.ci) || typeof v.rev !== 'string' || !GS_REC_REV_RE.test(v.rev)) return null;
  if (v.firm != null && !(typeof v.firm === 'string' && v.firm.length > 0 && v.firm.length <= 4096)) return null;
  return typeof v.save === 'string' && v.save.length > 0 ? { ci: v.ci, rev: v.rev, save: v.save, firm: v.firm ?? null } : null;
}

/**
 * A room's ask as the game server reads it: `f` the fight's name, `saves`, `blows` and `hurts`, each read whole or the
 * ask refused. Null when malformed. @param {any} m
 */
export function readBossAsk(m) {
  if (!m || typeof m !== 'object' || typeof m.f !== 'string' || !m.f || m.f.length > 128) return null;
  const list = (/** @type {unknown} */ v, /** @type {number} */ most, /** @type {(x: any) => any} */ read) => {
    if (v == null) return [];
    if (!Array.isArray(v) || v.length > most) return null;
    const out = v.map(read);
    return out.every(Boolean) ? out : null;
  };
  const saves = list(m.saves, BOSS_SAVES_MAX, readSave);
  const blows = list(m.blows, BOSS_BLOWS_MAX, readBlow);
  const hurts = list(m.hurts, BOSS_HURTS_MAX, readHurt);
  return saves && blows && hurts ? { f: m.f, saves, blows, hurts } : null;
}

/**
 * The game server's answer as the room reads it: `d` each blow's roll by its number (`[q, dmg]`), `need` the characters
 * whose save it holds no fold of, `v` each character's count (`[ci, hp, max, dead]`). Null when malformed.
 * @param {any} a
 */
export function readBossAnswer(a) {
  if (!a || typeof a !== 'object' || a.ok !== true) return null;
  const d = a.d ?? [];
  const need = a.need ?? [];
  const v = a.v ?? [];
  if (!Array.isArray(d) || d.length > BOSS_BLOWS_MAX || !d.every((x) => Array.isArray(x) && x.length === 2 && intIn(x[0], 0, 0x7fffffff) && typeof x[1] === 'number' && Number.isFinite(x[1]) && x[1] >= 0 && x[1] <= BOSS_DMG_MAX)) return null;
  if (!Array.isArray(need) || need.length > BOSS_BLOWS_MAX || !need.every((ci) => typeof ci === 'string' && REALM_CHARACTER_RE.test(ci))) return null;
  const vitOk = (/** @type {any} */ x) => Array.isArray(x) && x.length === 4 && typeof x[0] === 'string' && REALM_CHARACTER_RE.test(x[0]) && [x[1], x[2]].every((n) => typeof n === 'number' && Number.isFinite(n) && n >= 0) && (x[3] === 0 || x[3] === 1);
  if (!Array.isArray(v) || v.length > BOSS_HURTS_MAX || !v.every(vitOk)) return null;
  // the blows the record may be too old for (`st`, by their numbers): the room asks the home again
  const st = a.st ?? [];
  if (!Array.isArray(st) || st.length > BOSS_BLOWS_MAX || !st.every((q) => intIn(q, 0, 0x7fffffff))) return null;
  return { d: new Map(d.map(([q, n]) => [q, n])), need: new Set(need), v: v.map(([ci, hp, max, dead]) => ({ ci, hp, max, dead: dead === 1 })), st: new Set(st) };
}
