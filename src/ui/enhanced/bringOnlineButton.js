// @ts-check
// The Bring online button on an offline character's tile in the Online pane (ui/enhanced/enhancedMenu.js paneOnline).
// A character that can only play offline gets a dead button whose words say why, instead of a live button that fails
// at the service or does nothing (ACC1g's rule, which AUDIT SET D4 applied to the Test Room).

import { t } from '../../systems/textManager.js';

/** Customs is closed: no offline character comes online. The account service refuses every crossing
 *  (server-account/src/realm.js customsOpenOf), so the page offers none. */
export const CUSTOMS_OPEN = false;

/**
 * The button's words, and whether the character can only play offline, as every one does while customs is closed.
 * - A Test Room character: the realm boot refuses it whatever door it comes by (systems/testRoom.js).
 * - A copy of a realm character: customs can never let its new id in (systems/realmCopyMark.js).
 * @param {{ testRoom: boolean }} save
 * @param {{ realmCopy: boolean, customsOpen?: boolean }} character
 * @returns {{ label: string, offlineOnly: boolean }}
 */
export function bringOnlineButton(save, { realmCopy, customsOpen = CUSTOMS_OPEN }) {
  if (save.testRoom) return { label: t('menu.online.testRoomOffline', 'Test Room: offline only'), offlineOnly: true };
  if (realmCopy)
    return { label: t('menu.online.realmCopyOffline', 'Copied from online: offline only'), offlineOnly: true };
  if (!customsOpen) return { label: t('menu.online.offlineOnly', 'Offline only'), offlineOnly: true };
  return { label: t('menu.online.bring', 'Bring online'), offlineOnly: false };
}
