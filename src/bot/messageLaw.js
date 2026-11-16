// @ts-check
// A message the bot posts for a server: words, up to ten embeds with Discord's own parts, and link buttons. Read by
// both sides: the bot builds what it posts from it, and the panel draws the same thing as its live preview, so what a
// manager sees is what Discord is sent.

/** Discord's limits for a message and its embeds (the description held to the settings' own text bound). */
export const LIMITS = Object.freeze({
  content: 2000,
  embeds: 10,
  title: 256,
  description: 4000,
  fields: 25,
  fieldName: 256,
  fieldValue: 1024,
  footer: 2048,
  author: 256,
  url: 500,
  total: 6000,
  buttons: 25,
  buttonLabel: 80,
  buttonsInRow: 5,
});

/** The placeholders a link setting may hold: each is filled with an https address. */
export const LINK_SLOTS = Object.freeze(['avatar', 'server_icon', 'welcome_card']);
/** An embed's parts that are links. */
export const LINK_PARTS = Object.freeze(['authorUrl', 'authorIcon', 'url', 'thumbnail', 'image', 'footerIcon']);

/** A link setting: an https address, or a placeholder the bot fills with one. */
const LINK = `(https://\\S+|${LINK_SLOTS.map((slot) => `\\{${slot}\\}`).join('|')})`;
/** @param {string} label @returns {import('./botConfigLaw.js').TextField} */
const link = (label) => ({
  type: 'text',
  label,
  max: LIMITS.url,
  default: '',
  pattern: LINK,
  patternHelp: 'An https link, or {avatar}, {server_icon} or {welcome_card}.',
});
/** @param {string} label @param {number} max @param {boolean} [multiline] @returns {import('./botConfigLaw.js').TextField} */
const words = (label, max, multiline = false) => ({
  type: 'text',
  label,
  max,
  default: '',
  ...(multiline ? { multiline } : {}),
});

/** One embed's parts, as the settings hold them. @type {import('./botConfigLaw.js').Schema} */
export const EMBED_SCHEMA = Object.freeze({
  color: {
    type: 'text',
    label: 'Colour',
    max: 7,
    default: '#8a5a2b',
    pattern: '#[0-9a-fA-F]{6}',
    patternHelp: 'Use a # and six hex digits.',
  },
  authorName: words('Author', LIMITS.author),
  authorUrl: link('Author link'),
  authorIcon: link('Author icon'),
  title: words('Title', LIMITS.title),
  url: link('Title link'),
  description: words('Description', LIMITS.description, true),
  thumbnail: link('Thumbnail'),
  image: link('Image'),
  fields: {
    type: 'list',
    label: 'Fields',
    max: LIMITS.fields,
    default: [],
    of: {
      type: 'group',
      label: 'Field',
      fields: {
        name: words('Name', LIMITS.fieldName),
        value: words('Value', LIMITS.fieldValue, true),
        inline: { type: 'bool', label: 'Beside the one before', default: true },
      },
    },
  },
  footer: words('Footer', LIMITS.footer),
  footerIcon: link('Footer icon'),
  timestamp: { type: 'bool', label: 'Show the time it was sent', default: false },
});

/**
 * An emoji Discord takes on a button: a server's own as `<:name:id>`, or a picture character (with its joiners and
 * keycaps). Anything else - `:sword:`, a word - makes Discord refuse the whole message.
 */
export const EMOJI_PATTERN =
  '<a?:\\w{2,32}:\\d{5,25}>|(?:[\\uD800-\\uDBFF][\\uDC00-\\uDFFF]|[\\u00A9\\u00AE\\u203C-\\u3299\\uFE0F\\u200D\\u20E3]|[#*0-9](?=\\uFE0F?\\u20E3)){1,16}';

/** A link button under a message: its words or emoji, and where it leads. @type {import('./botConfigLaw.js').Schema} */
export const BUTTON_SCHEMA = Object.freeze({
  label: words('Label', LIMITS.buttonLabel),
  emoji: {
    ...words('Emoji', 64),
    pattern: EMOJI_PATTERN,
    patternHelp: "One emoji, or one of this server's own as <:name:id>.",
  },
  url: link('Link'),
});

/** A whole message: its words, its embeds and its link buttons. @type {import('./botConfigLaw.js').Schema} */
export const MESSAGE_SCHEMA = Object.freeze({
  content: words('Message', LIMITS.content, true),
  embeds: {
    type: 'list',
    label: 'Embeds',
    max: LIMITS.embeds,
    default: [],
    of: { type: 'group', label: 'Embed', fields: EMBED_SCHEMA },
  },
  buttons: {
    type: 'list',
    label: 'Link buttons',
    max: LIMITS.buttons,
    default: [],
    of: { type: 'group', label: 'Button', fields: BUTTON_SCHEMA },
  },
});

/** An embed with every part at its default, and the parts given. @param {Record<string, any>} [parts] */
export const blankEmbed = (parts = {}) => ({
  ...Object.fromEntries(
    Object.entries(EMBED_SCHEMA).map(([key, field]) => [key, structuredClone(/** @type {any} */ (field).default)]),
  ),
  ...parts,
});

/**
 * A message setting for a module's shape: its label, the placeholders its words may use, and what it starts as.
 * @param {string} label
 * @param {{ help?: string, vars?: string[], content?: string, embeds?: Record<string, any>[] }} [opts]
 * @returns {import('./botConfigLaw.js').MessageField}
 */
export const messageField = (label, { help, vars = [], content = '', embeds = [] } = {}) => ({
  type: 'message',
  label,
  ...(help ? { help } : {}),
  vars,
  default: { content, embeds: embeds.map((parts) => blankEmbed(parts)), buttons: [] },
});

/** Markdown in someone's words shown as they typed it. @param {unknown} text */
export const escapeText = (text) => String(text).replace(/([\\*_~`|>#[\]()-])/g, '\\$1');

/** The placeholders that hold a mention or a link, filled as they are. */
const AS_IS = new Set(['user', ...LINK_SLOTS]);

/**
 * An emoji as Discord's components take it: a server's own by its id, a plain one by its character, or null.
 * @param {unknown} text
 */
export function emojiOf(text) {
  const held = String(text ?? '').trim();
  const custom = /^<(a?):(\w+):(\d+)>$/.exec(held);
  if (custom) return { id: custom[3], name: custom[2], animated: custom[1] === 'a' };
  return held ? { name: held } : null;
}

/** Every placeholder a saved message's words, embeds and buttons name. @param {any} message @returns {Set<string>} */
export function slotsUsed(message) {
  const found = new Set();
  /** @param {unknown} held */
  const walk = (held) => {
    if (typeof held === 'string') for (const match of held.matchAll(/\{([a-z_.]+)\}/g)) found.add(match[1]);
    else if (Array.isArray(held)) held.forEach(walk);
    else if (held && typeof held === 'object') Object.values(held).forEach(walk);
  };
  walk(message);
  return found;
}

/**
 * A user's avatar address, or the default Discord draws for them.
 * @param {{ id?: unknown, avatar?: unknown, discriminator?: unknown } | null | undefined} user
 */
export function avatarUrl(user) {
  const id = String(user?.id ?? '');
  if (!/^\d{5,25}$/.test(id)) return '';
  if (user?.avatar) return `https://cdn.discordapp.com/avatars/${id}/${user.avatar}.png?size=256`;
  const legacy = Number(user?.discriminator);
  const index = legacy > 0 ? legacy % 5 : Number((BigInt(id) >> 22n) % 6n);
  return `https://cdn.discordapp.com/embed/avatars/${index}.png`;
}

/** A server's icon address, or none. @param {unknown} guildId @param {unknown} icon */
export const serverIconUrl = (guildId, icon) =>
  /^\d{5,25}$/.test(String(guildId ?? '')) && icon
    ? `https://cdn.discordapp.com/icons/${guildId}/${icon}.png?size=256`
    : '';

/**
 * Fill `{name}` placeholders; an unknown one stays as written, so a typo shows. Only the values' own keys count, so
 * `{constructor}` is never filled from the object's prototype.
 * @param {unknown} text @param {Record<string, string | number>} vars
 */
export const fillSlots = (text, vars) =>
  String(text ?? '').replace(/\{([a-z_.]+)\}/g, (whole, key) => (Object.hasOwn(vars, key) ? String(vars[key]) : whole));

/** A link once filled, if it is an https address; anything else is left out. @param {unknown} text @param {Record<string, string>} vars */
const linkOf = (text, vars) => {
  const filled = fillSlots(text, vars).trim();
  return /^https:\/\/\S+$/.test(filled) && filled.length <= LIMITS.url ? filled : '';
};

/** `#rrggbb` as Discord's number. @param {unknown} hex */
export const colorNumber = (hex) =>
  /^#[0-9a-fA-F]{6}$/.test(String(hex)) ? parseInt(String(hex).slice(1), 16) : 0x8a5a2b;

/** The characters of a built embed Discord counts toward its 6000: the one counting rule. @param {any} embed */
const counted = (embed) =>
  (embed.title?.length ?? 0) +
  (embed.description?.length ?? 0) +
  (embed.author?.name?.length ?? 0) +
  (embed.footer?.text?.length ?? 0) +
  (embed.fields ?? []).reduce(
    (/** @type {number} */ n, /** @type {any} */ field) => n + field.name.length + field.value.length,
    0,
  );

/** A saved embed's counted parts in the built shape, so one rule counts both. @param {any} saved */
const countedParts = (saved) => ({
  title: String(saved?.title ?? ''),
  description: String(saved?.description ?? ''),
  author: { name: String(saved?.authorName ?? '') },
  footer: { text: String(saved?.footer ?? '') },
  fields: (Array.isArray(saved?.fields) ? saved.fields : []).map((/** @type {any} */ field) => ({
    name: String(field?.name ?? ''),
    value: String(field?.value ?? ''),
  })),
});

/** The characters a saved message's embeds hold toward Discord's 6000, before placeholders are filled. @param {any} message */
export const messageSize = (message) =>
  (Array.isArray(message?.embeds) ? message.embeds : []).reduce(
    (/** @type {number} */ n, /** @type {any} */ saved) => n + counted(countedParts(saved)),
    0,
  );

/** Whether a built embed shows anything: Discord refuses one with only a colour, and the message with it. @param {any} embed */
const hasParts = (embed) =>
  ['author', 'title', 'description', 'thumbnail', 'image', 'fields', 'footer'].some((key) => key in embed);

/**
 * One embed as Discord takes it; one with no parts is left out of the message at its end. `marked` fills the parts
 * Discord reads markdown in; the author and footer, which it shows as typed, take `vars` as they are.
 * @param {any} saved @param {Record<string, string>} vars @param {Record<string, string>} marked @param {number} nowMs
 */
function embedOf(saved, vars, marked, nowMs) {
  const fill = (/** @type {unknown} */ text, /** @type {number} */ max) => fillSlots(text, marked).slice(0, max);
  const plain = (/** @type {unknown} */ text, /** @type {number} */ max) => fillSlots(text, vars).slice(0, max);
  /** @type {Record<string, any>} */
  const embed = { color: colorNumber(saved.color) };
  const authorName = plain(saved.authorName, LIMITS.author).trim();
  if (authorName) {
    embed.author = { name: authorName };
    const url = linkOf(saved.authorUrl, vars);
    const icon = linkOf(saved.authorIcon, vars);
    if (url) embed.author.url = url;
    if (icon) embed.author.icon_url = icon;
  }
  const title = fill(saved.title, LIMITS.title).trim();
  if (title) {
    embed.title = title;
    const url = linkOf(saved.url, vars);
    if (url) embed.url = url;
  }
  const description = fill(saved.description, LIMITS.description).trim();
  if (description) embed.description = description;
  const thumbnail = linkOf(saved.thumbnail, vars);
  if (thumbnail) embed.thumbnail = { url: thumbnail };
  const image = linkOf(saved.image, vars);
  if (image) embed.image = { url: image };
  // Discord refuses a field with no name or no value: an empty one is a zero-width space, and a field with neither goes
  const fields = (Array.isArray(saved.fields) ? saved.fields : [])
    .slice(0, LIMITS.fields)
    .map((/** @type {any} */ field) => ({
      name: fill(field.name, LIMITS.fieldName).trim(),
      value: fill(field.value, LIMITS.fieldValue).trim(),
      inline: field.inline !== false,
    }))
    .filter((field) => field.name || field.value)
    .map((field) => ({ name: field.name || '​', value: field.value || '​', inline: field.inline }));
  if (fields.length) embed.fields = fields;
  const footer = plain(saved.footer, LIMITS.footer).trim();
  if (footer) {
    embed.footer = { text: footer };
    const icon = linkOf(saved.footerIcon, vars);
    if (icon) embed.footer.icon_url = icon;
  }
  if (saved.timestamp === true) embed.timestamp = new Date(nowMs).toISOString();
  return embed;
}

/**
 * A message's link buttons as Discord's components: rows of five, each button with an https link and a label or an
 * emoji. A button with neither, or no link once filled, is left out.
 * @param {any} saved @param {Record<string, string>} vars
 */
function buttonRows(saved, vars) {
  const buttons = (Array.isArray(saved) ? saved : [])
    .slice(0, LIMITS.buttons)
    .map((/** @type {any} */ button) => {
      const label = fillSlots(button?.label, vars).trim().slice(0, LIMITS.buttonLabel);
      const emoji = emojiOf(button?.emoji);
      const url = linkOf(button?.url, vars);
      return url && (label || emoji)
        ? { type: 2, style: 5, url, ...(label ? { label } : {}), ...(emoji ? { emoji } : {}) }
        : null;
    })
    .filter(Boolean);
  const rows = [];
  for (let at = 0; at < buttons.length; at += LIMITS.buttonsInRow)
    rows.push({ type: 1, components: buttons.slice(at, at + LIMITS.buttonsInRow) });
  return rows;
}

/** @typedef {{ content?: string, embeds: any[], components?: any[] }} Payload */

/**
 * What Discord is sent for a saved message: placeholders filled from plain `vars` (markdown escaped where Discord reads
 * it), links checked, and Discord's limits held. Filled names can pass the 6000 a save was held to; then the last
 * descriptions are cut, then the last fields go, then the last embeds. No words: no `content`; no buttons: no rows.
 * @param {any} message @param {Record<string, string>} [vars] @param {number} [nowMs]
 * @returns {Payload}
 */
export function messagePayload(message, vars = {}, nowMs = Date.now()) {
  /** @type {Record<string, string>} */
  const marked = Object.fromEntries(
    Object.entries(vars).map(([key, value]) => [key, AS_IS.has(key) ? String(value) : escapeText(value)]),
  );
  const content = fillSlots(message?.content, marked).slice(0, LIMITS.content).trim();
  const embeds = (Array.isArray(message?.embeds) ? message.embeds : [])
    .slice(0, LIMITS.embeds)
    .map((/** @type {any} */ saved) => embedOf(saved, vars, marked, nowMs));
  let over = embeds.reduce((n, e) => n + counted(e), 0) - LIMITS.total;
  for (let i = embeds.length - 1; over > 0 && i >= 0; i--) {
    const description = embeds[i].description ?? '';
    const cut = Math.min(description.length, over);
    if (!cut) continue;
    embeds[i].description = description.slice(0, description.length - cut);
    if (!embeds[i].description) delete embeds[i].description;
    over -= cut;
  }
  for (let i = embeds.length - 1; over > 0 && i >= 0; i--) {
    const fields = embeds[i].fields ?? [];
    while (over > 0 && fields.length) {
      const gone = fields.pop();
      over -= gone.name.length + gone.value.length;
    }
    if (!fields.length) delete embeds[i].fields;
  }
  // one embed's title, author and footer are under 6000 together, so dropping whole embeds always ends within it
  while (over > 0 && embeds.length > 1) over -= counted(embeds.pop());
  const rows = buttonRows(message?.buttons, vars);
  return {
    ...(content ? { content } : {}),
    embeds: embeds.filter(hasParts),
    ...(rows.length ? { components: rows } : {}),
  };
}

/** Whether a built message posts nothing: Discord refuses one with no words, embeds or buttons. @param {Payload} payload */
export const payloadEmpty = (payload) => !payload.content && payload.embeds.length === 0 && !payload.components?.length;

/**
 * A built message as an edit of one already posted: what it no longer has is cleared, not kept from before.
 * @param {Payload} payload
 */
export const asEdit = (payload) => ({ content: '', components: [], ...payload });

/** Whether a saved message would post anything at all. @param {any} message @param {Record<string, string>} [vars] */
export const messageEmpty = (message, vars = {}) => payloadEmpty(messagePayload(message, vars, 0));
