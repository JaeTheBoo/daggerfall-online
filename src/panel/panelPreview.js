// @ts-check
// The composer's live preview: the bot's message drawn the way Discord draws it, from what Discord would be sent
// (src/bot/messageLaw.js messagePayload). Discord's markdown is read in full - headings, subtext, lists, quotes, code
// blocks, spoilers, masked links, mentions, server emoji and live timestamps - and every word is set as text. A link is
// followed only when it is https, and a picture comes only from an https address.

import { element } from './panelDom.js';

/** @typedef {import('./panelForm.js').FormContext} FormContext */

/** The samples the preview fills placeholders with: this server and the person signed in. @param {FormContext} ctx */
export function previewVars(ctx) {
  const preview = ctx.preview ?? {};
  return {
    user: '<@0>',
    name: preview.me?.name || 'Member',
    server: preview.guildName || 'Your server',
    count: (preview.memberCount ?? 1287).toLocaleString('en'),
    level: '5',
    avatar: preview.me?.avatar ?? '',
    server_icon: preview.guildIcon ?? '',
    welcome_card: preview.cardUrl ?? '',
    rank: preview.game?.rank || 'Pathfinder',
    character: preview.game?.character || preview.me?.name || 'Member',
  };
}

/** Discord's inline marks, each a named group. */
const INLINE =
  /\\(?<esc>[^\sA-Za-z0-9])|`(?<code>[^`\n]+?)`|\|\|(?<spoiler>[\s\S]+?)\|\||\*\*(?<bold>[\s\S]+?)\*\*|__(?<under>[\s\S]+?)__|~~(?<strike>[\s\S]+?)~~|\*(?<em1>[^*\s](?:[^*\n]*?[^*\s])?)\*|\b_(?<em2>[^_\n]+?)_\b|\[(?<label>[^\]\n]+)\]\(<?(?<href>https?:\/\/[^)\s>]+)>?\)|<(?<angle>https:\/\/[^>\s]+)>|(?<bare>https:\/\/[^\s<]*[^\s<.,:;"')\]])|<@!?(?<user>\d+)>|<@&(?<role>\d+)>|<#(?<channel>\d+)>|<(?<anim>a?):(?<ename>\w{2,32}):(?<eid>\d{5,25})>|<t:(?<ts>-?\d{1,13})(?::(?<tstyle>[tTdDfFR]))?>|(?<all>@everyone|@here)|(?<br>\n)/g;

/** A link that opens in a new tab and tells the page nothing. @param {string} href @param {Array<Node | string>} children */
const outLink = (href, children) => element('a', { href, target: '_blank', rel: 'noopener noreferrer' }, children);

/**
 * A live timestamp as Discord writes it for the person reading.
 * @param {number} unix seconds @param {string} style one of t T d D f F R @param {number} nowMs
 */
export function stampWords(unix, style, nowMs) {
  const at = new Date(unix * 1000);
  if (Number.isNaN(at.getTime())) return String(unix);
  /** @type {Intl.DateTimeFormatOptions} */
  const time = { hour: 'numeric', minute: '2-digit' };
  /** @type {Record<string, Intl.DateTimeFormatOptions>} */
  const shapes = {
    t: time,
    T: { ...time, second: '2-digit' },
    d: { year: 'numeric', month: '2-digit', day: '2-digit' },
    D: { year: 'numeric', month: 'long', day: 'numeric' },
    f: { year: 'numeric', month: 'long', day: 'numeric', ...time },
    F: { weekday: 'long', year: 'numeric', month: 'long', day: 'numeric', ...time },
  };
  if (style !== 'R') return at.toLocaleString(undefined, /** @type {any} */ (shapes[style] ?? shapes.f));
  const seconds = Math.round((at.getTime() - nowMs) / 1000);
  const steps = /** @type {const} */ ([
    ['year', 31_536_000],
    ['month', 2_592_000],
    ['day', 86_400],
    ['hour', 3_600],
    ['minute', 60],
    ['second', 1],
  ]);
  const [unit, size] = steps.find(([, step]) => Math.abs(seconds) >= step) ?? steps[5];
  return new Intl.RelativeTimeFormat(undefined, { numeric: 'auto' }).format(Math.round(seconds / size), unit);
}

/**
 * Discord's inline markdown put into `into` as nodes. Nothing is read as markup.
 * @param {HTMLElement} into @param {string} text @param {FormContext} ctx
 */
export function inlineInto(into, text, ctx) {
  let at = 0;
  for (const match of text.matchAll(INLINE)) {
    const found = /** @type {Record<string, string | undefined>} */ (match.groups);
    if (match.index > at) into.append(text.slice(at, match.index));
    at = match.index + match[0].length;
    /** @param {string} tag @param {string} inner @param {Record<string, string>} [attrs] */
    const wrapped = (tag, inner, attrs = {}) => {
      const node = element(tag, attrs);
      inlineInto(node, inner, ctx);
      into.append(node);
      return node;
    };
    if (found.esc !== undefined) into.append(found.esc);
    else if (found.code !== undefined) into.append(element('code', { class: 'dmd-code' }, [found.code]));
    else if (found.spoiler !== undefined) {
      const hidden = wrapped('span', found.spoiler, { class: 'dspoiler', title: 'Spoiler' });
      hidden.addEventListener('click', () => hidden.classList.toggle('shown', true));
    } else if (found.bold !== undefined) wrapped('strong', found.bold);
    else if (found.under !== undefined) wrapped('u', found.under);
    else if (found.strike !== undefined) wrapped('s', found.strike);
    else if (found.em1 !== undefined) wrapped('em', found.em1);
    else if (found.em2 !== undefined) wrapped('em', found.em2);
    else if (found.label !== undefined) {
      const label = element('span');
      inlineInto(label, found.label, ctx);
      into.append(/^https:\/\//.test(found.href ?? '') ? outLink(String(found.href), [label]) : label);
    } else if (found.angle !== undefined) into.append(outLink(found.angle, [found.angle]));
    else if (found.bare !== undefined) into.append(outLink(found.bare, [found.bare]));
    else if (found.user !== undefined) {
      const name = found.user === '0' ? previewVars(ctx).name : 'member';
      into.append(element('span', { class: 'dmention' }, [`@${name}`]));
    } else if (found.role !== undefined) {
      const role = ctx.roles.find((known) => known.id === found.role);
      into.append(element('span', { class: 'dmention' }, [`@${role?.name ?? 'role'}`]));
    } else if (found.channel !== undefined) {
      const channel = ctx.channels.find((known) => known.id === found.channel);
      into.append(element('span', { class: 'dmention' }, [`#${channel?.name ?? 'channel'}`]));
    } else if (found.eid !== undefined) {
      const kind = found.anim ? 'gif' : 'webp';
      into.append(
        element('img', {
          class: 'demoji',
          src: `https://cdn.discordapp.com/emojis/${found.eid}.${kind}?size=48`,
          alt: `:${found.ename}:`,
          title: `:${found.ename}:`,
          referrerpolicy: 'no-referrer',
        }),
      );
    } else if (found.ts !== undefined) {
      const words = stampWords(Number(found.ts), found.tstyle ?? 'f', Date.now());
      into.append(element('span', { class: 'dts' }, [words]));
    } else if (found.all !== undefined) into.append(element('span', { class: 'dmention' }, [found.all]));
    else into.append(element('br'));
  }
  if (at < text.length) into.append(text.slice(at));
}

/** @typedef {{ depth: number, ordered: boolean, start: number, text: string }} ListItem */

/** A run of list lines as nested lists, two spaces a level, as Discord nests them. @param {ListItem[]} items @param {FormContext} ctx */
function listNode(items, ctx) {
  /** @param {ListItem} item */
  const listFor = (item) => {
    const list = element(item.ordered ? 'ol' : 'ul', { class: 'dmd-list' });
    if (item.ordered && item.start !== 1) list.setAttribute('start', String(item.start));
    return list;
  };
  const root = listFor(items[0]);
  /** @type {Array<{ list: HTMLElement, last: HTMLElement | null }>} */
  const stack = [{ list: root, last: null }];
  for (const item of items) {
    while (stack.length > 1 && item.depth < stack.length - 1) stack.pop();
    let top = stack[stack.length - 1];
    if (item.depth > stack.length - 1 && top.last) {
      const inner = listFor(item);
      top.last.append(inner);
      top = { list: inner, last: null };
      stack.push(top);
    }
    const entry = element('li');
    inlineInto(entry, item.text, ctx);
    top.list.append(entry);
    top.last = entry;
  }
  return root;
}

/**
 * Lines of Discord's block markdown: headings, subtext, quotes (`>` a line, `>>>` the rest), lists and plain lines.
 * @param {HTMLElement} into @param {string} text @param {FormContext} ctx @param {boolean} quotes whether `>` quotes here
 */
function linesInto(into, text, ctx, quotes) {
  const lines = text.split('\n');
  /** @type {string[]} */
  let plain = [];
  const flush = () => {
    if (!plain.length) return;
    const block = element('div', { class: 'dmd-p' });
    plain.forEach((line, i) => {
      if (i) block.append(element('br'));
      inlineInto(block, line, ctx);
    });
    into.append(block);
    plain = [];
  };
  for (let i = 0; i < lines.length;) {
    const line = lines[i];
    /** @type {RegExpExecArray | null} */
    let found;
    if (quotes && line.startsWith('>>> ')) {
      flush();
      const quote = element('blockquote', { class: 'dmd-quote' });
      linesInto(quote, [line.slice(4), ...lines.slice(i + 1)].join('\n'), ctx, false);
      into.append(quote);
      return;
    }
    if (quotes && line.startsWith('> ')) {
      flush();
      const held = [];
      while (i < lines.length && lines[i].startsWith('> ')) held.push(lines[i++].slice(2));
      const quote = element('blockquote', { class: 'dmd-quote' });
      linesInto(quote, held.join('\n'), ctx, false);
      into.append(quote);
      continue;
    }
    if ((found = /^(#{1,3}) (\S.*)$/.exec(line))) {
      flush();
      const heading = element('div', { class: `dmd-h${found[1].length}` });
      inlineInto(heading, found[2], ctx);
      into.append(heading);
      i++;
      continue;
    }
    if ((found = /^-# (\S.*)$/.exec(line))) {
      flush();
      const small = element('div', { class: 'dmd-sub' });
      inlineInto(small, found[1], ctx);
      into.append(small);
      i++;
      continue;
    }
    if (/^ *(?:[-*]|\d{1,9}\.) \S/.test(line)) {
      flush();
      /** @type {ListItem[]} */
      const items = [];
      while (i < lines.length && (found = /^( *)([-*]|\d{1,9}\.) (\S.*)$/.exec(lines[i]))) {
        const ordered = /\d/.test(found[2]);
        // a top-level item of the other kind starts a list of its own
        if (items.length && !found[1] && ordered !== items[0].ordered) break;
        items.push({
          depth: Math.floor(found[1].length / 2),
          ordered,
          start: ordered ? parseInt(found[2], 10) : 1,
          text: found[3],
        });
        i++;
      }
      into.append(listNode(items, ctx));
      continue;
    }
    plain.push(line);
    i++;
  }
  flush();
}

/**
 * Discord's markdown put into `into` as nodes: code blocks first, then each run of lines between them.
 * `blocks: false` reads the inline marks alone, as Discord does in titles and field names.
 * @param {HTMLElement} into @param {string} text @param {FormContext} ctx @param {{ blocks?: boolean }} [o]
 */
export function markdownInto(into, text, ctx, { blocks = true } = {}) {
  if (!blocks) {
    inlineInto(into, text, ctx);
    return;
  }
  let at = 0;
  for (const match of text.matchAll(/```(?:([\w+-]{1,20})\n)?([\s\S]*?)```/g)) {
    if (match.index > at) linesInto(into, text.slice(at, match.index).replace(/\n$/, ''), ctx, true);
    into.append(element('pre', { class: 'dmd-pre' }, [element('code', {}, [match[2].replace(/^\n|\n$/g, '')])]));
    at = match.index + match[0].length;
  }
  if (at < text.length) linesInto(into, text.slice(at).replace(/^\n/, ''), ctx, true);
}

/** An image the preview shows, from an https address only. @param {string} url @param {string} cls @param {string} [alt] */
const picture = (url, cls, alt = '') =>
  element('img', { src: url, class: cls, alt, loading: 'lazy', referrerpolicy: 'no-referrer' });

/** Fields in rows as Discord lays them: inline ones side by side, three to a row (two beside a thumbnail). @param {any[]} fields @param {boolean} narrow */
function fieldRows(fields, narrow) {
  /** @type {any[][]} */
  const rows = [];
  for (const field of fields) {
    const last = rows.at(-1);
    if (field.inline && last && last[0].inline && last.length < (narrow ? 2 : 3)) last.push(field);
    else rows.push([field]);
  }
  return rows;
}

/** One embed as Discord draws it. @param {any} embed @param {FormContext} ctx */
function embedNode(embed, ctx) {
  const box = element('div', { class: 'dembed' });
  box.style.borderLeftColor = `#${embed.color.toString(16).padStart(6, '0')}`;
  const main = element('div', { class: 'dembed-main' });
  if (embed.author) {
    const author = element('div', { class: 'dembed-author' });
    if (embed.author.icon_url) author.append(picture(embed.author.icon_url, 'dembed-author-icon'));
    author.append(
      embed.author.url ? outLink(embed.author.url, [embed.author.name]) : element('span', {}, [embed.author.name]),
    );
    main.append(author);
  }
  if (embed.title) {
    const title = element('div', { class: 'dembed-title' });
    if (embed.url) {
      const link = outLink(embed.url, []);
      markdownInto(link, embed.title, ctx, { blocks: false });
      title.append(link);
    } else markdownInto(title, embed.title, ctx, { blocks: false });
    main.append(title);
  }
  if (embed.description) {
    const description = element('div', { class: 'dembed-description' });
    markdownInto(description, embed.description, ctx);
    main.append(description);
  }
  if (embed.fields) {
    const fields = element('div', { class: 'dembed-fields' });
    for (const row of fieldRows(embed.fields, !!embed.thumbnail)) {
      const line = element('div', { class: 'dembed-row' });
      for (const field of row) {
        const name = element('div', { class: 'dembed-field-name' });
        const value = element('div', { class: 'dembed-field-value' });
        markdownInto(name, field.name, ctx, { blocks: false });
        markdownInto(value, field.value, ctx);
        line.append(element('div', { class: 'dembed-field' }, [name, value]));
      }
      fields.append(line);
    }
    main.append(fields);
  }
  if (embed.image) main.append(picture(embed.image.url, 'dembed-image'));
  if (embed.footer || embed.timestamp) {
    const footer = element('div', { class: 'dembed-footer' });
    if (embed.footer?.icon_url) footer.append(picture(embed.footer.icon_url, 'dembed-footer-icon'));
    const when = embed.timestamp
      ? `Today at ${new Date(embed.timestamp).toLocaleTimeString([], { hour: 'numeric', minute: '2-digit' })}`
      : '';
    footer.append(element('span', {}, [[embed.footer?.text, when].filter(Boolean).join(' • ')]));
    main.append(footer);
  }
  box.append(main);
  if (embed.thumbnail) box.append(picture(embed.thumbnail.url, 'dembed-thumbnail'));
  return box;
}

/** A message's link buttons, in Discord's rows. @param {any[]} rows */
function buttonsNode(rows) {
  const box = element('div', { class: 'dbuttons' });
  for (const row of rows) {
    const line = element('div', { class: 'dbutton-row' });
    for (const button of row.components) {
      const parts = [];
      if (button.emoji?.id) {
        const kind = button.emoji.animated ? 'gif' : 'webp';
        const src = `https://cdn.discordapp.com/emojis/${button.emoji.id}.${kind}?size=48`;
        parts.push(
          element('img', { class: 'demoji', src, alt: `:${button.emoji.name}:`, referrerpolicy: 'no-referrer' }),
        );
      } else if (button.emoji?.name) parts.push(element('span', {}, [button.emoji.name]));
      if (button.label) parts.push(element('span', {}, [button.label]));
      parts.push(element('span', { class: 'dbutton-out', 'aria-hidden': 'true' }, ['↗']));
      line.append(
        element('a', { class: 'dbutton', href: button.url, target: '_blank', rel: 'noopener noreferrer' }, parts),
      );
    }
    box.append(line);
  }
  return box;
}

/**
 * The preview: the bot's message as Discord draws it, from what Discord would be sent.
 * @param {import('../bot/messageLaw.js').Payload} payload @param {FormContext} ctx
 */
export function previewNode(payload, ctx) {
  const body = element('div', { class: 'dmsg-body' }, [
    element('div', { class: 'dmsg-head' }, [
      element('span', { class: 'dmsg-name' }, ['DFO Bot']),
      element('span', { class: 'dmsg-tag' }, ['APP']),
      element('span', { class: 'dmsg-time' }, [
        `Today at ${new Date().toLocaleTimeString([], { hour: 'numeric', minute: '2-digit' })}`,
      ]),
    ]),
  ]);
  if (payload.content) {
    const content = element('div', { class: 'dmsg-content' });
    markdownInto(content, payload.content, ctx);
    body.append(content);
  }
  for (const embed of payload.embeds) body.append(embedNode(embed, ctx));
  if (payload.components?.length) body.append(buttonsNode(payload.components));
  if (!payload.content && !payload.embeds.length && !payload.components?.length)
    body.append(element('p', { class: 'dmsg-empty' }, ['Nothing is posted while this is empty.']));
  return element('div', { class: 'dmsg' }, [
    element('div', { class: 'dmsg-avatar', 'aria-hidden': 'true' }, ['DFO']),
    body,
  ]);
}
