// @ts-check
// The potion maker's hooks (ui/potionMakerWindow.js), one home. Daggerfall Unity's own maker: the grid is the pack and
// the cart, the Materials Bag after the cart; the recipes are the recipe items carried; a mix is minted by
// ItemBuilder.CreatePotion's one minter (loot.js); the spend never takes an enchanted twin; MakePotionService's
// empty-handed refusal reads the same lists. Online the maker is the classic one everywhere and earns no Alchemy
// experience, and says so: Alchemy is mixed on the Crafting page at an alchemy station (ui/professions/mixPage.js).
// Offline it says nothing. Where acts go through a home, a mix is asked of the realm (systems/item/craftAsk.js).
import { removeOne, addItem } from '../systems/inventory.js';
import { isIngredient } from '../systems/potions.js';
import { isPotionRecipe } from '../systems/useItem.js';
import { createPotion } from '../systems/loot/loot.js';
import { totalGoldAmount } from '../systems/court.js';
import { professionName } from '../net/professionLaw.js';
import { potionMakerDoor } from '../ui/professions/profPages.js';
import { t } from '../systems/textManager.js';
import { craftDoorPresses } from '../systems/item/craftDoor.js';

/** The words a classic mix says online: why it earned nothing (L10N4: read when said). */
export const POTION_DOOR_WORDS = Object.freeze({
  away: () =>
    t(
      'prof.maker.mixAway',
      "A potion made here earns no {profession} experience. Mix potions on the Crafting page at an alchemy station: an Alchemist's, a Mages Guild hall or your own home.",
      { profession: professionName('alchemy') },
    ),
});

/**
 * THE MAKER'S HOOKS (ui/potionMakerWindow.js): `player` the entity whose pack, cart and bag it reads and spends (the
 * host's playerEntity), `surface` the host's redraw of it, `icons` and `onClose` the window's own; `door` whether the
 * professions are this account's, read when it is asked (ui/professions/profPages.js potionMakerDoor - a test hands its own).
 * @param {{ player: any, surface?: () => void, icons: any, onClose?: () => void, door?: () => any }} deps
 */
export function potionMakerHooks({ player, surface = () => {}, icons, onClose, door = potionMakerDoor }) {
  const carried = () => [...(player.items ?? []), ...(player.wagonItems ?? []), ...(player.bagItems ?? [])];
  return {
    packItems: () => (player.items ??= []),
    // BAG1: THE SECOND LIST the walk reads is the cart's, and the Materials Bag's after it - the herbs a player gathered
    // are DFU's own plants, and DFU's mixer takes them wherever they are carried (read here, spent by takeOne below)
    wagonItems: () => [...(player.wagonItems ??= []), ...(player.bagItems ?? [])],
    // AUDIT 58: Refresh's gold label is GetGoldAmount (DaggerfallPotionMakerWindow.cs:138) - coins PLUS letters of credit
    // (PlayerEntity.cs:1313-1316), the reader the item maker, the spellbook and the character sheet take
    gold: () => totalGoldAmount(player),
    // AUDIT 63 F42: the picker's source is DFU's own - the recipe ITEMS carried, in the pack AND the wagon, each resolved
    // through GetPotionRecipe(item.PotionRecipeKey) (Refresh :143-153, :164-169); the carried scroll IS the knowledge. Key 0
    // is DFU's "no recipe" sentinel (potionRecipeKey([]) is 0, potions.js), so it never enters the set.
    recipeKeys: () => {
      const seen = new Set();
      for (const it of [...(player.items ?? []), ...(player.wagonItems ?? [])]) {
        if (isPotionRecipe(it) && it.potionRecipeKey) seen.add(it.potionRecipeKey);
      }
      return [...seen];
    },
    // ItemBuilder.CreatePotion (:324) - loot.js has minted these since E1 for random treasure; a mixed potion is the
    // same bottle carrying the same key, so there is one minter
    addPotion: (/** @type {any} */ recipe, /** @type {number} */ key) => {
      const bottle = createPotion(key);
      bottle.name = recipe.name;
      bottle.value = recipe.price;
      addItem(player.items, bottle);
      surface();
    },
    takeOne: (/** @type {number} */ templateIndex, /** @type {string} */ where, /** @type {string} */ group) => {
      const list = where === 'pack' ? player.items : (player.wagonItems ?? []);
      // F176: GetItem(group, template, allowEnchantedItem: false) (:338, :345) - the walk must not spend an enchanted twin
      // of the plain reagent that went in the pot (X11b: removeOne takes a TEMPLATE INDEX, not the item)
      if (removeOne(list, templateIndex, { group, allowEnchantedItem: false })) return true;
      // BAG1: the second list's second half - the Materials Bag, after the cart
      return where !== 'pack' && removeOne(player.bagItems ?? [], templateIndex, { group, allowEnchantedItem: false });
    },
    /** The mix asked first (ui/potionMakerWindow.js _mix): online, Daggerfall's mix and why it earned nothing; offline
     *  null, Daggerfall's mix with nothing said. */
    brew: () => (door() ? { classic: true, word: POTION_DOOR_WORDS.away() } : null),
    /**
     * The classic mix asked of the realm where acts go through a home (systems/item/craftAsk.js): the window's door
     * shape, `{ wait, answer }`, its answer `{ ok, text }` with `word` (why it earned nothing) on the yes. Null where the
     * mix is the page's own. @param {any[]} cauldron @param {string} [word]
     */
    mixAsk: (cauldron, word = '') => {
      const realm = craftDoorPresses({ payer: () => player, mix: null });
      if (!realm.mix) return null;
      const asked = realm.mix(cauldron);
      return {
        wait: asked.wait,
        answer: asked.answer.then((/** @type {any} */ r) => {
          if (r.ok) surface();
          return r.ok ? { ok: true, text: word } : { ok: false, text: r.text };
        }),
      };
    },
    /** MakePotionService (:670-686) scans the pack and the wagon for any ingredient, and the bag after them. */
    stocked: () => carried().some(isIngredient),
    icons,
    entity: player,
    onClose,
  };
}
