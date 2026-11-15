// @ts-check
// The paths the website adds to the account service, in one leaf the service and the site both read.

/** Public reads. */
export const SITE_NEWS_PATH = '/v1/site/news';
export const SITE_STATUS_PATH = '/v1/site/status';
/** Which of the site's features the service has on. */
export const SITE_CONFIG_PATH = '/v1/site/config';

/** A challenge for the proof of work a new account pays. */
export const PROOF_PATH = '/v1/auth/proof';

/** Signing a device in from the website: the device starts and asks, the signed-in account looks and approves. */
export const DEVICE_START_PATH = '/v1/auth/device/start';
export const DEVICE_POLL_PATH = '/v1/auth/device/poll';
export const DEVICE_LOOK_PATH = '/v1/auth/device/look';
export const DEVICE_APPROVE_PATH = '/v1/auth/device/approve';

/** Passkeys: signing in with one, and an account's own list. */
export const PASSKEY_LOGIN_START_PATH = '/v1/auth/passkey/start';
export const PASSKEY_LOGIN_FINISH_PATH = '/v1/auth/passkey/finish';
export const PASSKEYS_PATH = '/v1/account/passkeys';
export const PASSKEY_ADD_START_PATH = '/v1/account/passkeys/start';
export const PASSKEY_ADD_FINISH_PATH = '/v1/account/passkeys/finish';
export const PASSKEY_REMOVE_PATH = '/v1/account/passkeys/remove';

/** Signing one other device out. */
export const SESSION_CLOSE_PATH = '/v1/auth/sessions/close';

/** An account's own standing and privacy: what stands against it, its appeal, a copy of its data, its deletion. */
export const STANDING_PATH = '/v1/account/standing';
export const APPEAL_PATH = '/v1/account/appeal';
export const EXPORT_PATH = '/v1/account/export';
export const DELETE_PATH = '/v1/account/delete';
export const DELETE_CANCEL_PATH = '/v1/account/delete/cancel';
/** A banned account, which is given no session, proves its password here to read its standing and to appeal. */
export const BANNED_PATH = '/v1/auth/banned';

/** Discord: the account's link, the trip to Discord and back, and signing in with the link. */
export const DISCORD_LINK_PATH = '/v1/discord/link';
export const DISCORD_LINK_START_PATH = '/v1/discord/link/start';
export const DISCORD_UNLINK_PATH = '/v1/discord/unlink';
export const DISCORD_CALLBACK_PATH = '/v1/discord/callback';
export const DISCORD_LOGIN_START_PATH = '/v1/discord/login/start';

/** Public reads of players, each by a choice: the halls of champions, a character's page and its share card. */
export const SITE_HALLS_PATH = '/v1/site/halls';
export const SITE_CHARACTER_PATH = '/v1/site/character';
export const SITE_CARD_PATH = '/v1/site/card';
/** An account's own: which of its characters have a page, a gift code redeemed, and its browsers told by push. */
export const PUBLIC_CHARS_PATH = '/v1/account/public';
export const GIFT_PATH = '/v1/account/gift';
export const PUSH_PATH = '/v1/account/push';
