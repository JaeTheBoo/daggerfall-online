// @ts-check
// The naval host's half of a sea fight the server counts (systems/naval/seaFight.js), where the server holds the fleet.
// A ball of mine that strikes a ship of the sea is not laid here: the ship is met by her act, each volley's balls go
// as theirs, and what the judge counted is laid on her through the host's own strike, so her state, her crew's cries
// and the law follow as they always did. Another's blow on her lays nothing: her numbers are the judge's. Taken, her
// hold is the home's roll into the pack and, claimed, she is the record's ship; sunk, each of her casks is the home's
// roll as it is hauled. A legend's purse and piece are the home's when its count ends her.
import { doAct, actEntity } from '../../systems/realmActs.js';
import { yardHeld, yardShown } from '../yardHeld.js';
import { seaCraft, seaInTurn } from '../seaHeld.js';
import { captainsDue } from '../../systems/sigil/sigilSetPowers.js';
import { statScale } from '../../systems/naval/captainTree.js';
import { SHIP_CLASSES } from '../../systems/naval/navalShips.js';
import { loadOf } from '../../systems/naval/navalGunnery.js';
import { SHOT_ORDER } from '../../systems/naval/shotKinds.js';
import { BANDS } from '../../world/ethericSea.js';
import { fightRowOf, seaFightsOf, FIGHT_ZONES, FIGHT_SIDES, FIGHT_STATE } from '../../systems/naval/seaFight.js';
import { flotsamKeys } from '../../systems/naval/navalPlunder.js';
import { t } from '../../systems/textManager.js';

/** The haul's words: the home's gold and the pieces it laid in the pack. @param {number} gold @param {number} things */
const haulWords = (gold, things) =>
  t('sea.prize.haul', 'Your crew carries the plunder to your pack: {gold} gold and {n} things.', { gold, n: things });

/** The map pixel my ship sails at, as the fights last wired read it (`createSeaFightsOf` `at`). */
let sailAt = () => /** @type {{ x: number, y: number } | null} */ (null);

/**
 * Ship `entry` of the sea met by her act once, at map pixel `at` (`x`, `y`) the ship sails at: answers the promise of
 * it. A fight's first ball meets her, and so does a study through the glass, so the judge counts her from there.
 * @param {any} entry @param {{ x: number, y: number } | null} [at]
 */
export function seaMeetOf(entry, at = sailAt()) {
  if (entry?.fightMeet) return entry.fightMeet;
  const s = entry?.ship;
  const c = SHIP_CLASSES.indexOf(s?.cls);
  if (!s || !at || c < 0) return Promise.resolve({ ok: false, text: '' });
  const w = entry.ether ? 2 + BANDS.findIndex((b) => b.id === entry.ether) : entry.deep ? 1 : 0;
  if (s.damage) s.damage.held = true;
  entry.fightMeet = seaInTurn(() => doAct(actEntity(), 'seaMeet', { s: s.seed >>> 0, c, x: at.x, y: at.y, w }, { half: () => null }));
  return entry.fightMeet;
}

/**
 * The fights of one naval host, wired from its own: `host` its deps (`say`, `captain`), `sea` its ships by id,
 * `strike(entry, hurt, by)` its blow on a ship, `myId()` mine, `where()` the waters it sails (`px`, `py`), `splash(point)`
 * a cask's sound. @param {any} host @param {Map<string, any>} sea @param {(entry: any, hurt: any, by: any) => void} strike
 * @param {() => any} myId @param {() => any} where @param {(point: any) => void} splash
 */
export function createSeaFights(host, sea, strike, myId, where, splash) {
  return createSeaFightsOf({
    say: (text) => host.say?.(text, 4),
    land: (entry, hurt) => {
      if (sea.get(entry.id) === entry) strike(entry, hurt, myId());
    },
    at: () => (Number.isFinite(where()?.px) ? { x: where().px, y: where().py } : null),
    stats: () => host.captain?.stats?.() ?? null,
    uidOf: (s) => Number(String(s).slice(String(s).indexOf(':') + 1)),
    splash,
  });
}

/**
 * The fights, on their own doors: `say(text)`, `land(entry, hurt)` the host's strike of the judge's count, `at()` the
 * map pixel the ship sails at, `stats()` the captain's stars, `uidOf(shooter)` a boat of mine's number, `splash(point)`.
 * @param {{ say: (text: string) => void, land: (entry: any, hurt: any) => void, at: () => { x: number, y: number } | null,
 *   stats: () => any, uidOf: (shooter: string) => number, splash?: (point: any) => void }} deps
 */
export function createSeaFightsOf(deps) {
  sailAt = deps.at;
  /** The casks asked for and not yet answered, by her seed and place. @type {Set<string>} */
  const asked = new Set();
  /** The balls of a volley struck in one turn of the page, sent together. @type {Map<string, { entry: any, a: any }>} */
  const pending = new Map();

  /** A cask of class `from` and lot `lot` of a ship the judge sank and not yet hauled: her seed and its place, or null.
   *  Two such ships' casks are alike, and each place is hauled once. @param {unknown} from @param {unknown} lot */
  function sunkCask(from, lot) {
    for (const r of seaFightsOf(actEntity()).f) {
      const cls = SHIP_CLASSES[r[1]];
      if (r[5] !== FIGHT_STATE.sunk || cls?.id !== from) continue;
      const i = flotsamKeys(cls, r[0]).findIndex((k, n) => k === lot && !(r[8] & (1 << n)) && !asked.has(`${r[0]}:${n}`));
      if (i >= 0) {
        asked.add(`${r[0]}:${i}`);
        return { s: r[0], n: i };
      }
    }
    return null;
  }
  /** Ship `entry` met by her act once: answers the promise of it. @param {any} entry */
  const meet = (entry) => seaMeetOf(entry, deps.at());
  /** The judge's count laid on ship `entry`: what it took past what she shows. @param {any} entry */
  function shown(entry) {
    const row = fightRowOf(actEntity(), entry.ship.seed >>> 0);
    const d = entry.ship.damage;
    if (!row) return;
    const hurt = { hull: Math.max(0, Math.ceil(d.hull - row[2])), sail: Math.max(0, Math.ceil(d.sail - row[3])), crew: Math.max(0, d.crew - row[4]), fire: row[10] > (entry.fightFires ?? 0) };
    entry.fightFires = row[10];
    if (hurt.hull || hurt.sail || hurt.crew || hurt.fire) deps.land(entry, hurt);
  }
  /** A refusal said once a fight, so a broadside of them is one word. @param {any} entry @param {any} r */
  function refusal(entry, r) {
    if (r?.ok || entry.fightTold || !r?.text) return;
    entry.fightTold = true;
    deps.say(r.text);
  }
  /** The balls gathered under `key` sent as one act, after the meeting. @param {string} key */
  async function send(key) {
    const p = pending.get(key);
    pending.delete(key);
    if (!p) return;
    const met = await meet(p.entry);
    if (!met?.ok) return refusal(p.entry, met);
    const r = await seaCraft('seaShot', p.a);
    refusal(p.entry, r);
    shown(p.entry);
    // a legend's end: her purse and her piece are the home's
    if (r.ok && (r.gold > 0 || r.things > 0)) deps.say(haulWords(r.gold, r.things));
  }

  return {
    /** Whether the server counts the sea's fights now. */
    held: () => yardHeld(),
    /**
     * A ball on ship `entry` of the sea, `e` its hit and `zone` where it struck: the judge's to count where the server
     * holds the fleet - mine sent, another's laid nowhere on a ship the judge counts. Answers whether it is handled.
     * @param {any} entry @param {any} e @param {string} zone @param {boolean} mine
     */
    ball(entry, e, zone, mine) {
      if (!yardHeld() || entry?.owner) return false;
      if (!mine) return !!entry.fightMeet;
      const blast = e.type === 'blast';
      const d = blast ? 3 : FIGHT_SIDES.indexOf(e.side);
      const z = FIGHT_ZONES.indexOf(blast ? 'hull' : zone);
      if (d < 0 || z < 0) return true;
      const v = (blast ? Number(e.id) : Number(e.volley)) >>> 0;
      const key = `${entry.id}:${v}`;
      const p = pending.get(key);
      if (p && p.a.z.length < 8) {
        p.a.z.push(z);
        return true;
      }
      const stats = deps.stats() ?? null;
      const load = blast ? 0 : Math.max(0, SHOT_ORDER.indexOf(loadOf(e.gun, e.shot ?? null) ?? 'round'));
      const harm = statScale(stats, 'harm') * captainsDue().guns;
      const a = { s: entry.ship.seed >>> 0, u: deps.uidOf(e.shooter), d, l: load, v, z: [z], p: [harm, Number(stats?.grape) || 0, Number(stats?.chain) || 0, Number(stats?.heated) || 0] };
      pending.set(key, { entry, a });
      void Promise.resolve().then(() => send(key));
      return true;
    },
    /**
     * A ball of mine `e` named as `ball` names a volley's for the judge: my ship's number, her side, the load, the
     * volley and the captain's stars. The sea serpent's guns go so. Null for one it cannot name. @param {any} e
     */
    named(e) {
      const blast = e?.type === 'blast';
      const d = blast ? 3 : FIGHT_SIDES.indexOf(e?.side);
      const u = deps.uidOf(e?.shooter);
      if (d < 0 || !Number.isSafeInteger(u) || u < 0) return null;
      const stats = deps.stats() ?? null;
      const l = blast ? 0 : Math.max(0, SHOT_ORDER.indexOf(loadOf(e.gun, e.shot ?? null) ?? 'round'));
      const harm = blast ? 1 : statScale(stats, 'harm') * captainsDue().guns;
      return { u, d, l, v: (blast ? Number(e.id) : Number(e.volley)) >>> 0, p: [harm, Number(stats?.grape) || 0, Number(stats?.chain) || 0, Number(stats?.heated) || 0] };
    },
    /**
     * Her hold's lots as they are drawn, taken: where the server holds the fleet none here, and the home's act rolls
     * them into the pack once, said; else `local`, the page's own roll. A fishing boat's catch draws no lot.
     * @param {any} entry @param {(key: string, tier: number) => any[]} local
     */
    lots(entry, local) {
      if (!yardHeld()) return local;
      return () => {
        if (entry.fightTaken) return [];
        entry.fightTaken = true;
        void (async () => {
          await meet(entry);
          const r = await seaCraft('seaTake', { s: entry.ship.seed >>> 0 });
          deps.say(r.ok ? haulWords(r.gold, r.things) : r.text);
        })();
        return [];
      };
    },
    /**
     * Ship `entry` claimed on prize deed `deed`: where the server holds the fleet she joins the record's ships by her
     * act, on the deed's number, so the yard sells her and her guns count by the record. Answers her fate's word.
     * @param {any} entry @param {any} deed
     */
    claimed(entry, deed) {
      if (yardHeld() && Number.isSafeInteger(deed?.UID))
        void meet(entry)
          .then(() => seaInTurn(() => doAct(actEntity(), 'seaClaim', { s: entry.ship.seed >>> 0, u: deed.UID }, { half: () => null })))
          .then((r) => (r.ok ? yardShown() : deps.say(r.text)));
      return 'claim';
    },
    /**
     * Cask `e` hauled: one of a ship the judge sank, her class's and her lot's, is the home's roll into the pack, said,
     * and answers true; any other cask is the host's own. @param {any} e
     */
    cask(e) {
      if (!yardHeld()) return false;
      const c = sunkCask(e?.from, e?.lot);
      if (!c) return false;
      if (e.point) deps.splash?.(e.point);
      void seaCraft('seaCask', c).then((r) => deps.say(r.ok ? haulWords(r.gold, r.things) : r.text));
      return true;
    },
  };
}
