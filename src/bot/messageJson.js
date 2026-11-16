// @ts-check
// A message setting to and from the JSON Discord takes, so a design moves between the panel and other tools: a
// Discord message (`content`, `embeds`, `components`), a Discohook backup (`messages[].data`), a list of embeds, or one
// embed. Placeholders travel as written. What the settings cannot hold is left out and named.

import { LIMITS, blankEmbed, emojiOf } from './messageLaw.js';

/** A colour number as `#rrggbb`. @param {unknown} value */
const hexOf = (value) =>
  Number.isInteger(value) && Number(value) >= 0 && Number(value) <= 0xffffff
    ? `#${Number(value).toString(16).padStart(6, '0')}`
    : '#8a5a2b';

/** @param {unknown} text */
const str = (text) => (typeof text === 'string' ? text : '');

/** An emoji as the settings write it. @param {any} emoji */
const emojiText = (emoji) =>
  emoji?.id ? `<${emoji.animated ? 'a' : ''}:${emoji.name ?? 'emoji'}:${emoji.id}>` : str(emoji?.name);

/** One Discord embed as the settings hold it. @param {any} embed */
const embedFrom = (embed) =>
  blankEmbed({
    color: hexOf(embed?.color),
    authorName: str(embed?.author?.name),
    authorUrl: str(embed?.author?.url),
    authorIcon: str(embed?.author?.icon_url),
    title: str(embed?.title),
    url: str(embed?.url),
    description: str(embed?.description),
    thumbnail: str(embed?.thumbnail?.url),
    image: str(embed?.image?.url),
    fields: (Array.isArray(embed?.fields) ? embed.fields : []).map((/** @type {any} */ field) => ({
      name: str(field?.name),
      value: str(field?.value),
      inline: field?.inline === true,
    })),
    footer: str(embed?.footer?.text),
    footerIcon: str(embed?.footer?.icon_url),
    timestamp: !!embed?.timestamp,
  });

/** Whether an object reads as one embed rather than a message. @param {any} held */
const looksLikeEmbed = (held) =>
  !('content' in held) &&
  !('embeds' in held) &&
  ['title', 'description', 'fields', 'author', 'image'].some((k) => k in held);

/**
 * A message setting from Discord's JSON, with what was left out. Null when the text is not JSON of any known shape.
 * @param {string} text
 * @returns {{ message: { content: string, embeds: any[], buttons: any[] }, left: string[] } | null}
 */
export function messageFromJson(text) {
  /** @type {any} */
  let held;
  try {
    held = JSON.parse(text);
  } catch {
    return null;
  }
  if (Array.isArray(held)) held = { embeds: held };
  if (!held || typeof held !== 'object') return null;
  if (Array.isArray(held.messages)) held = held.messages[0]?.data ?? held.messages[0] ?? {};
  if (looksLikeEmbed(held)) held = { embeds: [held] };
  if (!('content' in held) && !Array.isArray(held.embeds) && !Array.isArray(held.components)) return null;
  const left = [];
  const embeds = Array.isArray(held.embeds) ? held.embeds : [];
  if (embeds.length > LIMITS.embeds) left.push(`${embeds.length - LIMITS.embeds} embeds past ten`);
  const buttons = [];
  let others = 0;
  for (const row of Array.isArray(held.components) ? held.components : []) {
    for (const part of Array.isArray(row?.components) ? row.components : []) {
      if (part?.type === 2 && part.style === 5 && typeof part.url === 'string')
        buttons.push({ label: str(part.label), emoji: emojiText(part.emoji), url: part.url });
      else others++;
    }
  }
  if (others) left.push(`${others} parts that are not link buttons`);
  if (Array.isArray(held.attachments) && held.attachments.length) left.push('attached files');
  return {
    message: {
      content: str(held.content),
      embeds: embeds.slice(0, LIMITS.embeds).map(embedFrom),
      buttons: buttons.slice(0, LIMITS.buttons),
    },
    left,
  };
}

/**
 * A message setting as Discord's JSON, placeholders as written, ready for another tool. Empty parts are left out.
 * @param {any} message @param {number} [nowMs] the time an embed that shows it carries
 */
export function messageToJson(message, nowMs = Date.now()) {
  /** @param {Record<string, any>} parts */
  const kept = (parts) =>
    Object.fromEntries(Object.entries(parts).filter(([, value]) => value !== '' && value !== undefined));
  const embeds = (Array.isArray(message?.embeds) ? message.embeds : []).map((/** @type {any} */ e) =>
    kept({
      color: /^#[0-9a-fA-F]{6}$/.test(str(e?.color)) ? parseInt(e.color.slice(1), 16) : undefined,
      author: e?.authorName
        ? kept({ name: e.authorName, url: str(e.authorUrl), icon_url: str(e.authorIcon) })
        : undefined,
      title: str(e?.title),
      url: str(e?.url),
      description: str(e?.description),
      thumbnail: e?.thumbnail ? { url: e.thumbnail } : undefined,
      image: e?.image ? { url: e.image } : undefined,
      fields: e?.fields?.length
        ? e.fields.map((/** @type {any} */ field) => ({
            name: str(field.name),
            value: str(field.value),
            inline: field.inline !== false,
          }))
        : undefined,
      footer: e?.footer ? kept({ text: e.footer, icon_url: str(e.footerIcon) }) : undefined,
      timestamp: e?.timestamp === true ? new Date(nowMs).toISOString() : undefined,
    }),
  );
  const buttons = (Array.isArray(message?.buttons) ? message.buttons : []).map((/** @type {any} */ b) =>
    kept({ type: 2, style: 5, label: str(b?.label), url: str(b?.url), emoji: emojiOf(b?.emoji) ?? undefined }),
  );
  const components = [];
  for (let at = 0; at < buttons.length; at += LIMITS.buttonsInRow)
    components.push({ type: 1, components: buttons.slice(at, at + LIMITS.buttonsInRow) });
  return { content: str(message?.content), embeds, ...(components.length ? { components } : {}) };
}
