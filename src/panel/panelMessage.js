// @ts-check
// A message setting drawn as a composer: its words, up to ten embeds with every part Discord offers, and beside them
// a live preview drawn the way Discord shows it. The preview is built by the same law the bot posts with
// (src/bot/messageLaw.js messagePayload), each placeholder filled with a sample, so what is drawn is what is sent.
// Every word is set as text, and a link is followed only when it is https.

import { EMBED_SCHEMA, LIMITS, messagePayload, messageSize } from '../bot/messageLaw.js';
import { defaults } from '../bot/botConfigLaw.js';
import { element } from './panelDom.js';

/** @typedef {import('./panelForm.js').FormContext} FormContext */
/** @typedef {import('./panelForm.js').Bound} Bound */

let composerCount = 0;
let checkCount = 0;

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
  };
}

const MARK =
  /(\*\*([\s\S]+?)\*\*)|(__([\s\S]+?)__)|(~~([\s\S]+?)~~)|(\*([^*\n]+?)\*)|(_([^_\n]+?)_)|(`([^`\n]+?)`)|(\[([^\]\n]+)\]\((https:\/\/[^)\s]+)\))|(<@!?(\d+)>)|(<@&(\d+)>)|(<#(\d+)>)|(@everyone|@here)|(\n)|\\([\\*_~`|>#[\]()-])/g;

/**
 * Discord's markdown, as much of it as a message's look needs, put into `into` as nodes: bold, underline, strike,
 * italic, code, links, mentions of members, roles and channels, line breaks, and a backslash that keeps the mark
 * after it as typed. Nothing is read as markup.
 * @param {HTMLElement} into @param {string} text @param {FormContext} ctx
 */
export function markdownInto(into, text, ctx) {
  let at = 0;
  for (const match of text.matchAll(MARK)) {
    if (match.index > at) into.append(text.slice(at, match.index));
    at = match.index + match[0].length;
    /** @param {string} tag @param {string} inner @param {string} [cls] */
    const wrapped = (tag, inner, cls) => {
      const node = element(tag, cls ? { class: cls } : {});
      markdownInto(node, inner, ctx);
      into.append(node);
    };
    if (match[1]) wrapped('strong', match[2]);
    else if (match[3]) wrapped('u', match[4]);
    else if (match[5]) wrapped('s', match[6]);
    else if (match[7]) wrapped('em', match[8]);
    else if (match[9]) wrapped('em', match[10]);
    else if (match[11]) into.append(element('code', {}, [match[12]]));
    else if (match[13])
      into.append(element('a', { href: match[15], target: '_blank', rel: 'noopener noreferrer' }, [match[14]]));
    else if (match[16]) {
      const name = match[17] === '0' ? previewVars(ctx).name : 'member';
      into.append(element('span', { class: 'dmention' }, [`@${name}`]));
    } else if (match[18]) {
      const role = ctx.roles.find((known) => known.id === match[19]);
      into.append(element('span', { class: 'dmention' }, [`@${role?.name ?? 'role'}`]));
    } else if (match[20]) {
      const channel = ctx.channels.find((known) => known.id === match[21]);
      into.append(element('span', { class: 'dmention' }, [`#${channel?.name ?? 'channel'}`]));
    } else if (match[22]) into.append(element('span', { class: 'dmention' }, [match[22]]));
    else if (match[23]) into.append(element('br'));
    else into.append(match[24]);
  }
  if (at < text.length) into.append(text.slice(at));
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
      embed.author.url
        ? element('a', { href: embed.author.url, target: '_blank', rel: 'noopener noreferrer' }, [embed.author.name])
        : element('span', {}, [embed.author.name]),
    );
    main.append(author);
  }
  if (embed.title) {
    const title = element('div', { class: 'dembed-title' });
    if (embed.url) {
      const link = element('a', { href: embed.url, target: '_blank', rel: 'noopener noreferrer' });
      markdownInto(link, embed.title, ctx);
      title.append(link);
    } else markdownInto(title, embed.title, ctx);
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
        markdownInto(name, field.name, ctx);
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

/**
 * The preview: the bot's message as Discord draws it, from what Discord would be sent.
 * @param {{ content?: string, embeds: any[] }} payload @param {FormContext} ctx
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
  if (!payload.content && !payload.embeds.length)
    body.append(element('p', { class: 'dmsg-empty' }, ['Nothing is posted while this is empty.']));
  return element('div', { class: 'dmsg' }, [
    element('div', { class: 'dmsg-avatar', 'aria-hidden': 'true' }, ['DFO']),
    body,
  ]);
}

/** A saved message in the composer's own shape: every embed with every part. @param {any} value */
function modelOf(value) {
  const blank = defaults(EMBED_SCHEMA);
  return {
    content: String(value?.content ?? ''),
    embeds: (Array.isArray(value?.embeds) ? value.embeds : []).map((/** @type {any} */ embed) => ({
      ...structuredClone(blank),
      ...embed,
      fields: (Array.isArray(embed?.fields) ? embed.fields : []).map((/** @type {any} */ field) => ({
        name: '',
        value: '',
        inline: true,
        ...field,
      })),
    })),
  };
}

/**
 * Draw a message setting as a composer with its live preview.
 * @param {import('../bot/botConfigLaw.js').MessageField} field @param {any} value @param {FormContext} ctx @param {string} path
 * @returns {Bound}
 */
export function bindMessage(field, value, ctx, path) {
  const uid = `m${++composerCount}`;
  const model = modelOf(value);
  /** Each input's note for the bot's refusals, by the path the bot names. @type {Map<string, HTMLElement>} */
  const notes = new Map();
  const opened = new WeakSet(model.embeds.slice(0, 1));
  /** The model part the person last typed in: a redraw makes new boxes, so the part is kept, not its box. */
  /** @type {{ owner: Record<string, any>, key: string } | null} */
  let lastSpot = null;
  /** This drawing's box for each model part, by its owner and key. @type {Map<object, Map<string, HTMLInputElement>>} */
  let boxes = new Map();
  const note = element('p', { class: 'field-error', role: 'alert' });
  const previewBox = element('div', { class: 'preview', 'aria-label': `${field.label}: preview` });
  const total = element('p', { class: 'field-help' });
  const editor = element('div', { class: 'composer-editor' });

  const redrawPreview = () => {
    previewBox.replaceChildren(previewNode(messagePayload(model, previewVars(ctx)), ctx));
    const size = messageSize(model);
    total.textContent = `Embeds: ${size.toLocaleString('en')} of ${LIMITS.total.toLocaleString('en')} characters.`;
    total.classList.toggle('over', size > LIMITS.total);
  };

  /**
   * One text input bound to a part of the model (`owner[key]`): its label, its counter where the bound is long, its note.
   * @param {string} label @param {string} at the bot's path for it @param {Record<string, any>} owner @param {string} key
   * @param {{ max: number, multiline?: boolean, placeholder?: string }} opts
   */
  const textBox = (label, at, owner, key, opts) => {
    const id = `${uid}-${notes.size}`;
    const box = /** @type {HTMLInputElement} */ (
      element(opts.multiline ? 'textarea' : 'input', {
        id,
        maxlength: String(opts.max),
        ...(opts.placeholder ? { placeholder: opts.placeholder } : {}),
      })
    );
    box.value = String(owner[key] ?? '');
    box.disabled = ctx.disabled;
    if (!boxes.has(owner)) boxes.set(owner, new Map());
    boxes.get(owner)?.set(key, box);
    const count = element('span', { class: 'field-help count' });
    const counted = () => {
      count.textContent = opts.max >= 256 ? `${box.value.length} / ${opts.max}` : '';
    };
    counted();
    box.addEventListener('focus', () => {
      lastSpot = { owner, key };
    });
    box.addEventListener('input', () => {
      owner[key] = box.value;
      counted();
      redrawPreview();
    });
    const fieldNote = element('p', { class: 'field-error', role: 'alert' });
    notes.set(at, fieldNote);
    return element('div', { class: 'field' }, [element('label', { for: id }, [label, ' ', count]), box, fieldNote]);
  };
  /** @param {string} label @param {() => boolean} get @param {(on: boolean) => void} put */
  const checkBox = (label, get, put) => {
    const id = `${uid}-c${++checkCount}`;
    const box = /** @type {HTMLInputElement} */ (element('input', { id, type: 'checkbox' }));
    box.checked = get();
    box.disabled = ctx.disabled;
    box.addEventListener('change', () => {
      put(box.checked);
      redrawPreview();
    });
    return element('div', { class: 'field inline-check' }, [box, element('label', { for: id }, [label])]);
  };
  /** @param {string} label @param {() => void} act @param {boolean} [off] */
  const small = (label, act, off = false) => {
    const node = /** @type {HTMLButtonElement} */ (
      element('button', { type: 'button', class: 'plaque small' }, [label])
    );
    node.disabled = ctx.disabled || off;
    node.addEventListener('click', () => {
      act();
      drawEditor();
      redrawPreview();
    });
    return node;
  };
  /** Move an item of a list by one, or not at all at its end. @param {any[]} list @param {number} at @param {number} by */
  const move = (list, at, by) => {
    const to = at + by;
    if (to < 0 || to >= list.length) return;
    [list[at], list[to]] = [list[to], list[at]];
  };

  /** @param {any} embed @param {number} i */
  const embedCard = (embed, i) => {
    const at = `${path}.embeds[${i}]`;
    /** @param {string} key @param {string} label @param {{ max: number, multiline?: boolean, placeholder?: string }} opts */
    const part = (key, label, opts) => textBox(label, `${at}.${key}`, embed, key, opts);
    /** @param {string} key @param {string} label */
    const linkPart = (key, label) => part(key, label, { max: LIMITS.url, placeholder: 'https://...' });
    const colourId = `${uid}-colour-${i}`;
    const colour = /** @type {HTMLInputElement} */ (element('input', { id: colourId, type: 'color' }));
    colour.value = /^#[0-9a-fA-F]{6}$/.test(embed.color) ? embed.color : '#8a5a2b';
    colour.disabled = ctx.disabled;
    colour.addEventListener('input', () => {
      embed.color = colour.value;
      redrawPreview();
    });
    const fields = element('div', { class: 'composer-fields' });
    embed.fields.forEach((/** @type {any} */ row, /** @type {number} */ j) => {
      const fieldAt = `${at}.fields[${j}]`;
      fields.append(
        element('div', { class: 'composer-field' }, [
          textBox(`Field ${j + 1} name`, `${fieldAt}.name`, row, 'name', { max: LIMITS.fieldName }),
          textBox(`Field ${j + 1} value`, `${fieldAt}.value`, row, 'value', {
            max: LIMITS.fieldValue,
            multiline: true,
          }),
          checkBox(
            'Beside the one before',
            () => row.inline,
            (on) => {
              row.inline = on;
            },
          ),
          element('div', { class: 'acts' }, [
            small('Up', () => move(embed.fields, j, -1), j === 0),
            small('Down', () => move(embed.fields, j, 1), j === embed.fields.length - 1),
            small('Remove field', () => embed.fields.splice(j, 1)),
          ]),
        ]),
      );
    });
    const title = embed.title || embed.authorName || embed.description.slice(0, 40) || 'Empty';
    const card = /** @type {HTMLDetailsElement} */ (
      element('details', { class: 'composer-embed' }, [element('summary', {}, [`Embed ${i + 1}: ${title}`])])
    );
    card.open = opened.has(embed);
    card.addEventListener('toggle', () => {
      if (card.open) opened.add(embed);
      else opened.delete(embed);
    });
    card.append(
      element('div', { class: 'field' }, [element('label', { for: colourId }, ['Colour']), colour]),
      element('fieldset', { class: 'group' }, [
        element('legend', {}, ['Author']),
        part('authorName', 'Name', { max: LIMITS.author }),
        linkPart('authorUrl', 'Link'),
        linkPart('authorIcon', 'Icon'),
      ]),
      part('title', 'Title', { max: LIMITS.title }),
      linkPart('url', 'Title link'),
      part('description', 'Description', { max: LIMITS.description, multiline: true }),
      linkPart('thumbnail', 'Thumbnail (small, top right)'),
      linkPart('image', 'Image (large, below)'),
      element('fieldset', { class: 'group' }, [
        element('legend', {}, ['Fields']),
        fields,
        small(
          'Add field',
          () => embed.fields.push({ name: '', value: '', inline: true }),
          embed.fields.length >= LIMITS.fields,
        ),
      ]),
      element('fieldset', { class: 'group' }, [
        element('legend', {}, ['Footer']),
        part('footer', 'Words', { max: LIMITS.footer }),
        linkPart('footerIcon', 'Icon'),
        checkBox(
          'Show the time it was sent',
          () => embed.timestamp === true,
          (on) => {
            embed.timestamp = on;
          },
        ),
      ]),
      element('div', { class: 'acts' }, [
        small('Move up', () => move(model.embeds, i, -1), i === 0),
        small('Move down', () => move(model.embeds, i, 1), i === model.embeds.length - 1),
        small(
          'Copy',
          () => {
            const copy = structuredClone(embed);
            opened.add(copy);
            model.embeds.splice(i + 1, 0, copy);
          },
          model.embeds.length >= LIMITS.embeds,
        ),
        small('Remove embed', () => model.embeds.splice(i, 1)),
      ]),
    );
    return card;
  };

  /**
   * A placeholder put where the person was typing, as if they had typed it: in this drawing's box for that part, or
   * the message's own box once that part is gone.
   * @param {string} slot
   */
  const insert = (slot) => {
    const spotBox = lastSpot ? boxes.get(lastSpot.owner)?.get(lastSpot.key) : null;
    const box = spotBox ?? /** @type {HTMLTextAreaElement | null} */ (editor.querySelector('textarea'));
    if (!box || box.disabled) return;
    const start = box.selectionStart ?? box.value.length;
    const end = box.selectionEnd ?? start;
    box.value = `${box.value.slice(0, start)}${slot}${box.value.slice(end)}`;
    box.setSelectionRange?.(start + slot.length, start + slot.length);
    box.dispatchEvent(new window.Event('input'));
    box.focus();
  };

  function drawEditor() {
    notes.clear();
    boxes = new Map();
    const slots = field.vars.length
      ? element('div', { class: 'composer-slots' }, [
          element('span', { class: 'field-help' }, ['Placeholders: ']),
          ...field.vars.map((name) => {
            const chip = /** @type {HTMLButtonElement} */ (
              element(
                'button',
                { type: 'button', class: 'plaque small', title: `Put {${name}} where you were typing` },
                [`{${name}}`],
              )
            );
            chip.disabled = ctx.disabled;
            chip.addEventListener('mousedown', (event) => event.preventDefault());
            chip.addEventListener('click', () => insert(`{${name}}`));
            return chip;
          }),
        ])
      : null;
    editor.replaceChildren(
      ...(slots ? [slots] : []),
      textBox('Message', `${path}.content`, model, 'content', { max: LIMITS.content, multiline: true }),
      ...model.embeds.map(embedCard),
      element('div', { class: 'acts' }, [
        small(
          'Add embed',
          () => {
            const fresh = { ...defaults(EMBED_SCHEMA), fields: [] };
            opened.add(fresh);
            model.embeds.push(fresh);
          },
          model.embeds.length >= LIMITS.embeds,
        ),
      ]),
      total,
    );
  }

  drawEditor();
  redrawPreview();
  const box = element('div', { class: 'field message' }, [
    element('p', { class: 'field-label' }, [field.label]),
    ...(field.help ? [element('p', { class: 'field-help' }, [field.help])] : []),
    element('div', { class: 'composer' }, [
      editor,
      element('div', { class: 'composer-preview' }, [element('p', { class: 'field-help' }, ['Preview']), previewBox]),
    ]),
    note,
  ]);
  return {
    el: box,
    read: () => structuredClone({ content: model.content, embeds: model.embeds }),
    mark: (at, message) => {
      const target = notes.get(at);
      if (target) {
        target.textContent = message;
        return true;
      }
      if (at !== path && !at.startsWith(`${path}.`)) return false;
      note.textContent = message;
      return true;
    },
  };
}
