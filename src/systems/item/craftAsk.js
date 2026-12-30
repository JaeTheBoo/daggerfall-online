// @ts-check
// A craft asked of the realm where acts go through a home (itemActs.js): the craft's own refusal first, on what the
// page holds, then the act; on its yes the home's answer is laid on what the character carries (craftBook.js
// craftLaid), so the piece the page shows is the one the server made. Offline the craft's own function runs, as before,
// and so does a craft on a piece the realm cannot name: under `claims` off the home gives single pieces no id.
// The Reforge's window and the pack's presses take these in place of the functions that rolled on the page.
import { doAct, actThroughHome, actAskingText } from '../realmActs.js';
import { craftLaid } from '../../net/realm/craftBook.js';
import { PIECE_UID_RE, stacks, stackKeyOf } from '../../net/realm/pieceBook.js';
import { SERVICE_PIECES_MOST } from '../../net/realm/actKinds.js';
import { notifyEquipChange, unequipItem } from '../equip.js';
import { enchantNowMinutes } from '../enchantments.js';
import { noteAct } from '../questlines/qlActs.js';
import { homeNamesPieces } from '../homeClaims.js';
import {
  reforgeRefusal,
  honeRefusal,
  imbueRefusal,
  imbueTarget,
  imbuePrice,
  reforgePrice,
  honePrice,
  salvageRefusal,
  salvageShards,
  salvageMany,
  honePiece,
  reforgePiece,
  imbuePiece,
  returnSetGems,
} from '../reforge.js';
import { liftRefusal, liftPrice } from '../loot/lootCurse.js';
import { imprintMakeRefusal, imprintSetRefusal, makeImprintGem, setImprintGem, turnOldImprints } from '../loot/lootImprint.js';
import { setSpecialGem, specialGemSetRefusal } from '../specialGems/specialGemSet.js';
import { foodStage } from '../survival/food.js';
import { t } from '../textManager.js';
import { audio } from '../audio.js';
import { SOUND } from '../soundClips.js';

const unnamedText = () => t('realm.service.unnamed', 'The realm does not hold one of those pieces yet. Try again in a moment.');
const uidOk = (/** @type {any} */ it) => typeof it?.uid === 'string' && PIECE_UID_RE.test(it.uid);
/** Whether the realm can name a single piece: by its id, or soon, where the home gives every piece one. @param {any} it */
const named = (it) => uidOk(it) || homeNamesPieces();

/** Whether the crafts are the realm's now: acts go through a home. With `piece`, whether the realm can name it: a stack
 *  by its key, a single piece as `named` says. @param {any} [piece] */
export const craftServed = (piece) => actThroughHome() && (piece === undefined || stacks(piece) || named(piece));

/**
 * Craft `k` with arguments `a` asked of the realm for `entity`: on the yes, the pieces the home laid are laid on the
 * character's lists, a worn piece's wearer folded again, or the piece taken off (`unequip`, as the maker's enchant
 * does). `id` and `onLate` are doAct's. Answers `{ ok, text, pc }`, `pc` the pieces as laid, and the home's voucher `v`.
 * @param {any} entity @param {string} k @param {any} a
 * @param {{ unequip?: boolean, id?: string | null, onLate?: ((out: import('../realmActs.js').ActAnswer) => boolean) | null }} [o]
 * @returns {Promise<{ ok: boolean, text: string, pc: import('../../net/realm/craftBook.js').CraftPieces | null, v?: string }>}
 */
export async function askCraft(entity, k, a, { unequip = false, id = null, onLate = null } = {}) {
  /** @type {import('../../net/realm/craftBook.js').CraftPieces | null} */
  let laid = null;
  const out = await doAct(entity, k, a, {
    half: (_gold, r) => {
      laid = r?.pc ? craftLaid(entity, r.pc) : null;
      const changed = new Set((laid?.b ?? []).map((it) => it.uid));
      const worn = (entity?.items ?? []).filter((/** @type {any} */ it) => changed.has(it?.uid) && it.equipSlot != null);
      if (unequip) for (const it of worn) unequipItem(entity, it);
      else if (worn.length) notifyEquipChange(entity);
      return laid;
    },
    id,
    onLate,
  });
  return { ok: out.ok, text: out.text, pc: laid, ...(typeof out.v === 'string' ? { v: out.v } : {}) };
}

/**
 * A press on one piece: refused at once with the craft's own reason (`why`), else asked of the realm. On the yes
 * `after` adds what the window reads beside `ok`; a refusal carries the realm's words (`text`).
 * @param {any} entity @param {string} k @param {any} item @param {any} a @param {string | null} why
 * @param {() => Record<string, unknown>} [after]
 */
async function pressed(entity, k, item, a, why, after = () => ({})) {
  if (why) return { ok: false, reason: why };
  if (!uidOk(item)) return { ok: false, text: unnamedText() };
  const out = await askCraft(entity, k, { u: item.uid, ...a });
  return out.ok ? { ok: true, ...after() } : { ok: false, text: out.text };
}

/**
 * Pieces salvaged through the realm, in parts of SERVICE_PIECES_MOST, one after another. A piece the realm cannot name
 * is broken on the page, as offline. Answers `{ ok, count, shards, refused }` as reforge.js salvageMany does, `text`
 * the realm's words for a part it refused.
 * @param {any} entity @param {any[]} pieces
 */
export async function salvageAsk(entity, pieces) {
  const all = [...new Set(Array.isArray(pieces) ? pieces : [])];
  const here = salvageMany(
    all.filter((it) => !named(it)),
    { items: entity?.items },
  );
  /** @type {{ item: any, reason: string }[]} */
  const refused = [
    ...here.refused,
    ...all.flatMap((it) => {
      const why = named(it) ? (salvageRefusal(it) ?? (uidOk(it) ? null : 'gone')) : null;
      return why ? [{ item: it, reason: why }] : [];
    }),
  ];
  const open = all.filter((it) => named(it) && !refused.some((r) => r.item === it));
  let count = here.count;
  let shards = here.shards;
  let text = '';
  for (let i = 0; i < open.length; i += SERVICE_PIECES_MOST) {
    const part = open.slice(i, i + SERVICE_PIECES_MOST);
    const worth = new Map(part.map((it) => [it.uid, salvageShards(it)]));
    const out = await askCraft(entity, 'salvage', { u: part.map((it) => it.uid) });
    if (!out.ok) {
      text = out.text;
      for (const it of part) refused.push({ item: it, reason: 'realm' });
      continue;
    }
    for (const uid of out.pc?.x ?? []) {
      count++;
      shards += worth.get(uid) ?? 0;
    }
  }
  return { ok: count > 0, count, shards, refused, ...(text ? { text } : {}) };
}

/**
 * The ordinary gems set in `item` given back (reforge.js returnSetGems): asked of the realm where it holds the piece,
 * else done on the page. A piece the realm has no id for yet answers not ok, to be asked again.
 * @param {any} entity @param {any} item @returns {Promise<{ ok: boolean }>}
 */
export async function gemReturnAsk(entity, item) {
  if (!craftServed(item)) return { ok: returnSetGems(item, entity).ok };
  if (!uidOk(item)) return { ok: false };
  const out = await askCraft(entity, 'gemReturn', { u: item.uid });
  return { ok: out.ok };
}

/**
 * An imprint gem set in a piece (loot/lootImprint.js setImprintGem): asked of the realm where it holds them, else done
 * on the page. Answers `{ ok }`, with `reason` or the realm's `text` for a refusal.
 * @param {any} entity @param {any} item @param {any} gem
 * @returns {Promise<{ ok: boolean, reason?: string, text?: string }>}
 */
export async function imprintSetAsk(entity, item, gem) {
  if (!craftServed(item)) return setImprintGem(item, gem, entity);
  if (!uidOk(gem)) return { ok: false, text: unnamedText() };
  return pressed(entity, 'imprintSet', item, { g: gem.uid }, imprintSetRefusal(item, gem));
}

/**
 * A special gem set in a piece (specialGems/specialGemSet.js setSpecialGem), asked and answered as imprintSetAsk is.
 * @param {any} entity @param {any} item @param {any} gem
 * @returns {Promise<{ ok: boolean, reason?: string, text?: string }>}
 */
async function gemSetAsk(entity, item, gem) {
  if (!craftServed(item)) return setSpecialGem(item, gem, entity);
  if (!uidOk(gem)) return { ok: false, text: unnamedText() };
  return pressed(entity, 'gemSet', item, { g: gem.uid }, specialGemSetRefusal(item, gem));
}

/**
 * Some of the imprints held as a count turned into bound gems (loot/lootImprint.js turnOldImprints): by the realm where
 * it holds the character, else on the page. Answers how many, 0 where none was turned. @param {any} entity
 */
export async function imprintTurnAsk(entity) {
  if (!craftServed()) {
    const turned = turnOldImprints(entity);
    return turned.ok ? turned.count : 0;
  }
  const out = await askCraft(entity, 'imprintTurn', {});
  return out.ok ? (out.pc?.n?.length ?? 0) : 0;
}

/**
 * The Reforge's presses (ui/reforgeWindow.js deps) asked of the realm where acts go through a home, each answering
 * a promise of what its own function answers; offline `deps` stand as the host built them. The payer is the host's.
 * @param {any} deps
 */
export function craftPresses(deps) {
  if (!craftServed()) return deps;
  const who = () => deps.payer?.() ?? null;
  const pressedBy = (/** @type {string} */ k, /** @type {any} */ item, /** @type {any} */ a, /** @type {string | null} */ why, /** @type {() => Record<string, unknown>} */ after = () => ({})) =>
    pressed(who(), k, item, a, why, after);
  /** What runs on a piece the realm cannot name: the host's own press `k`, else the craft's own function `here`.
   *  @param {string} k @param {(...args: any[]) => any} here @returns {(...args: any[]) => any} */
  const own = (k, here) => (typeof deps[k] === 'function' ? deps[k] : here);
  return {
    ...deps,
    reforge: (/** @type {any} */ item, /** @type {number} */ line) => {
      if (!named(item)) return own('reforge', (it, x) => reforgePiece(it, x, who()))(item, line);
      const price = reforgePrice(item);
      return pressedBy('reforge', item, { x: line }, reforgeRefusal(item, line, who()), () => {
        noteAct('piece-reforged');
        return { price };
      });
    },
    hone: (/** @type {any} */ item, /** @type {number} */ line) => {
      if (!named(item)) return own('hone', (it, x) => honePiece(it, x, who()))(item, line);
      const price = honePrice(item);
      return pressedBy('hone', item, { x: line }, honeRefusal(item, line, who()), () => ({ price }));
    },
    imbue: (/** @type {any} */ item) => {
      if (!named(item)) return own('imbue', (it) => imbuePiece(it, who()))(item);
      const tier = imbueTarget(item);
      const price = imbuePrice(item);
      return pressedBy('imbue', item, {}, imbueRefusal(item, who()), () => ({ tier, price }));
    },
    ...(deps.lift
      ? {
          lift: (/** @type {any} */ item) => {
            if (!named(item)) return deps.lift(item);
            const price = liftPrice(item);
            return pressedBy('curseLift', item, {}, liftRefusal(item, who()), () => {
              audio.playOneShot(SOUND.GoldPieces, 1);
              return { price };
            });
          },
        }
      : {}),
    /** A Legendary made into an imprint gem, its power in a gem of `stoneId`. */
    imprintMake: (/** @type {any} */ item, /** @type {string} */ stoneId) =>
      named(item)
        ? pressedBy('imprintMake', item, { g: stoneId }, imprintMakeRefusal(item, stoneId, who()))
        : makeImprintGem(item, stoneId, who()),
    /** An imprint gem set in a Rare. */
    imprintSet: (/** @type {any} */ item, /** @type {any} */ gem) => imprintSetAsk(who(), item, gem),
    /** A special gem set in a piece. */
    gemSet: (/** @type {any} */ item, /** @type {any} */ gem) => gemSetAsk(who(), item, gem),
    salvage: (/** @type {any} */ item) =>
      salvageAsk(who(), [item]).then((r) => (r.ok ? { ok: true, shards: r.shards } : { ok: false, reason: r.refused[0]?.reason === 'realm' ? undefined : r.refused[0]?.reason, text: r.text })),
    salvageAll: (/** @type {any[]} */ pieces) => salvageAsk(who(), pieces),
    /** The classic potion maker's mix of `cauldron` (its units, as the window holds them): the host's door shape. */
    mix: (/** @type {any[]} */ cauldron) => ({
      wait: actAskingText(),
      answer: askCraft(who(), 'potionMix', { c: cauldron.map((it) => [it.templateIndex, it.group]) }),
    }),
    /** A raw food cooked at a fire, off the pack (`i`) or the Materials Bag (`b`). */
    cook: (/** @type {any} */ raw, /** @type {'i' | 'b'} */ w) =>
      askCraft(who(), 'cook', { t: raw.templateIndex, g: raw.group, s: foodStage(raw), w }).then((out) => ({ ok: out.ok, text: out.text })),
    /** The Item Maker's enchant: `picks` as its pickers took them (itemActs.js enchantPicked), a new name, the share off. */
    enchant: (/** @type {any} */ item, /** @type {any[]} */ picks, /** @type {{ name?: string, discount?: number }} */ { name, discount = 0 } = {}) => {
      const ref = uidOk(item) ? { u: item.uid } : stacks(item) ? { k: stackKeyOf(item) } : null;
      if (!ref) return Promise.resolve({ ok: false, text: unnamedText() });
      const a = { ...ref, e: picks, ...(name ? { nm: name } : {}), ...(discount > 0 ? { d: discount } : {}), m: enchantNowMinutes() };
      return askCraft(who(), 'enchant', a, { unequip: true }).then((out) => ({ ok: out.ok, text: out.text }));
    },
  };
}
