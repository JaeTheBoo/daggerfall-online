// @ts-check
// What the player wears, told to the game server as it changes (systems/wearLaw.js, net/gsWear.js). The server judges
// each worn set on its own copy of the character and lays it there, so its next roll reads it. A set it refuses is
// laid back here as the server holds it, with one plain line: the page shows the server's word, never its own. And what
// each other player of the room wears is drawn as the server holds it (`kit`), not as their page says it.
import { addEquipChangeListener } from '../systems/equip.js';
import { wornOf, wornKey, wornPieces, layWorn, unnamedSlots } from '../systems/wearLaw.js';
import { readGsWorn, readGsKit, GS_WEAR_N_MAX } from '../net/gsWear.js';
import { tradeoffPicksOf } from '../systems/loot/tradeoffPicks.js';
import { heldGemPicks } from '../systems/specialGems/gemPicks.js';
import { CAPE_SLOTS, lookCapesHidden } from '../systems/capeShown.js';
import { setMidScreenText } from '../ui/midScreenText.js';
import { t } from '../systems/textManager.js';

/** How often the worn set is looked at with no change told: a piece worn before the home named it is told once named. */
export const WEAR_LOOK_MS = 500;

/** The line a refused set shows, by the server's reason, in the player's language. @param {string|undefined} why */
export function wearRefusedLine(why) {
  if (why === 'unheld') return t('net.wear.unheld', 'That piece is not in your pack on the server yet. Try again in a moment.');
  if (why === 'hands') return t('net.wear.hands', 'Your hands are full.');
  if (why === 'forbidden') return t('net.wear.forbidden', 'Your class cannot wear that.');
  return t('net.wear.slot', 'That piece cannot be worn there.');
}

/**
 * A peer's look, worn as the server holds it: its rows in place of the look's own. A weapon keeps the glow the look
 * gave the same piece in that slot, which only its owner's page knows, and a cape stays hidden where the look hides it.
 * @param {any} look @param {any[]} rows readGsKit's
 */
export function dressedLook(look, rows) {
  const hidden = lookCapesHidden(look);
  const glowAt = new Map((Array.isArray(look?.items) ? look.items : []).filter((it) => it?.glow).map((it) => [it.equipSlot, it]));
  const items = [];
  for (const row of rows) {
    if (hidden && CAPE_SLOTS.includes(row.equipSlot)) continue;
    const was = glowAt.get(row.equipSlot);
    items.push(was && was.templateIndex === row.templateIndex && was.material === row.material ? { ...row, glow: was.glow } : row);
  }
  return { ...look, items };
}

/**
 * The wear host for one game server socket. `send` sends a frame on it, `entity` is the player, `session` the relay's
 * session (its peers), `say` shows a line.
 * @param {{ send: (frame: object) => boolean, entity: any, session: () => any, now?: () => number, say?: (text: string) => void }} io
 */
export function createGsWearHost({ send, entity, session, now = () => performance.now(), say = setMidScreenText }) {
  let live = false;
  let q = 0;
  /** The set told last and the choices with it, as toldKey makes it; null when the server is owed one. */
  let sentKey = null;
  let dirty = false;
  let lookedAt = -Infinity;
  /** What the server holds each other player of the room wears, by relay id, and the look laid from it. */
  const kits = new Map();
  const laid = new Map();
  addEquipChangeListener((e) => {
    if (e === entity) dirty = true;
  });

  /** What the player wears, the trade-offs they picked and the gems they turned on or off, as one key. */
  const toldKey = () =>
    `${wornKey(wornOf(entity), unnamedSlots(entity))}|${tradeoffPicksOf(entity.tradeoffPicks)}|${heldGemPicks(entity.gemPicks)}`;

  /** The set told when it differs from the one told last. */
  const tell = (nowMs) => {
    if (!dirty && nowMs - lookedAt < WEAR_LOOK_MS) return;
    dirty = false;
    lookedAt = nowMs;
    const key = toldKey();
    if (key === sentKey) return;
    const keep = unnamedSlots(entity);
    const picks = tradeoffPicksOf(entity.tradeoffPicks);
    const gemPicks = heldGemPicks(entity.gemPicks);
    const n = (q % GS_WEAR_N_MAX) + 1;
    if (!send({ t: 'wear', q: n, worn: wornOf(entity), ...(keep.length ? { x: keep } : {}), ...(picks.length ? { tp: picks } : {}), ...(gemPicks.length ? { gp: gemPicks } : {}) })) return;
    q = n;
    sentKey = key;
  };

  /** Each peer the server tells of wears its kit: laid again when the relay replaced its look. */
  const dress = () => {
    const peers = session()?.peers;
    if (!peers?.get) return;
    for (const [id, rows] of kits) {
      const p = peers.get(id);
      if (!p?.look || p.look === laid.get(id)) continue;
      p.look = dressedLook(p.look, rows);
      laid.set(id, p.look);
    }
  };

  return {
    /** A welcome: this server holds what the player wears from now, so the set is told it afresh. */
    welcome() {
      live = true;
      sentKey = null;
      dirty = true;
      kits.clear();
      laid.clear();
    },
    stop() {
      live = false;
      kits.clear();
      laid.clear();
    },
    /** The server's answer to a set: a refusal of the latest one lays the server's set back. @param {any} frame */
    worn(frame) {
      const a = readGsWorn(frame);
      if (!a || a.ok || a.q !== q || !a.worn) return;
      layWorn(entity, wornPieces(entity, a.worn));
      sentKey = toldKey();
      say(wearRefusedLine(a.why));
    },
    /** What the server holds other players of the room wear. @param {any} frame */
    kit(frame) {
      for (const { id, items } of readGsKit(frame) ?? []) {
        laid.delete(id);
        if (items) kits.set(id, items);
        else kits.delete(id);
      }
    },
    pump() {
      if (!live) return;
      tell(now());
      dress();
    },
  };
}
