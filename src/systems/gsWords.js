// @ts-check
// What a player reads when the game server's word differs from what the page showed: a body it rolled no list
// for, a blow it refused. Each is one short line, held here so they are routed to the text core in one place: the
// constant is the English, its reader the player's language.
import { t } from './textManager.js';

/** A body whose foe the game server should have held and did not: it carries nothing, and this says why. */
export const GS_UNSERVED_BODY_TEXT = 'The body has no treasure. The server did not hold this foe.';
export const gsUnservedBodyText = () => t('gs.words.unservedBody', GS_UNSERVED_BODY_TEXT);
/** A body left behind over a map cell's edge, where a mate who fought for it still stands: it is searched from
 *  the side it fell on. */
export const GS_BODY_AWAY_TEXT = 'You cannot search this body from this side. Walk to its far side and try again.';
export const gsBodyAwayText = () => t('gs.words.bodyAway', GS_BODY_AWAY_TEXT);
/** A swing that reached a foe on the page and that the server refused: no hit, and no miss either. */
export const GS_BLOW_REFUSED_TEXT = 'That blow did not count.';
export const gsBlowRefusedText = () => t('gs.words.blowRefused', GS_BLOW_REFUSED_TEXT);
