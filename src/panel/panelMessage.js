// @ts-check
// A message setting drawn as a composer: its words, up to ten embeds with every part Discord offers and its link
// buttons, and beside them a live preview (panelPreview.js) built by the same law the bot posts with, each placeholder
// filled with a sample, so what is drawn is what is sent. Every change can be undone, typing a pause at a time.

import { EMBED_SCHEMA, LIMITS, messagePayload, messageSize } from '../bot/messageLaw.js';
import { defaults } from '../bot/botConfigLaw.js';
import { element } from './panelDom.js';
import { previewNode, previewVars } from './panelPreview.js';
import { insertTools, jsonTools, messageTools } from './panelComposerTools.js';

/** @typedef {import('./panelForm.js').FormContext} FormContext */
/** @typedef {import('./panelForm.js').Bound} Bound */

/** How many steps back the composer keeps. */
export const HISTORY_MAX = 100;
/** A pause in typing this long starts a new step to undo. */
export const TYPING_PAUSE_MS = 800;
/** The link settings a picture can be uploaded for. */
const PICTURE_KEYS = new Set(['authorIcon', 'thumbnail', 'image', 'footerIcon']);
/** The picture kinds the bot keeps. */
const PICTURE_TYPES = 'image/png,image/jpeg,image/gif,image/webp';

let composerCount = 0;
let checkCount = 0;

/** A saved message in the composer's own shape: every embed with every part, every button with its three. @param {any} value */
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
    buttons: (Array.isArray(value?.buttons) ? value.buttons : []).map((/** @type {any} */ button) => ({
      label: '',
      emoji: '',
      url: '',
      ...button,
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
  /** Steps back and forward, each the whole message as it was. @type {string[]} */
  const past = [];
  /** @type {string[]} */
  const future = [];
  /** The part last typed in and when, so one burst of typing is one step. */
  let typing = { owner: /** @type {object | null} */ (null), key: '', at: 0 };
  const note = element('p', { class: 'field-error', role: 'alert' });
  const toolNote = element('p', { class: 'field-help', role: 'status' });
  const previewBox = element('div', { class: 'preview', 'aria-label': `${field.label}: preview` });
  const total = element('p', { class: 'field-help' });
  const editor = element('div', { class: 'composer-editor' });
  /** @param {string} words */
  const say = (words) => {
    toolNote.textContent = words;
  };

  const redrawPreview = () => {
    previewBox.replaceChildren(previewNode(messagePayload(model, previewVars(ctx)), ctx));
    const size = messageSize(model);
    total.textContent = `Embeds: ${size.toLocaleString('en')} of ${LIMITS.total.toLocaleString('en')} characters.`;
    total.classList.toggle('over', size > LIMITS.total);
  };

  const current = () => structuredClone({ content: model.content, embeds: model.embeds, buttons: model.buttons });
  const undoButton = /** @type {HTMLButtonElement} */ (
    element('button', { type: 'button', class: 'plaque small' }, ['Undo'])
  );
  const redoButton = /** @type {HTMLButtonElement} */ (
    element('button', { type: 'button', class: 'plaque small' }, ['Redo'])
  );
  const showHistory = () => {
    undoButton.disabled = ctx.disabled || !past.length;
    redoButton.disabled = ctx.disabled || !future.length;
  };
  /** Keep the message as it is now as a step back, before a change. */
  const remember = () => {
    past.push(JSON.stringify(current()));
    if (past.length > HISTORY_MAX) past.shift();
    future.length = 0;
    showHistory();
  };
  /** @param {string[]} from @param {string[]} to */
  const travel = (from, to) => {
    const held = from.pop();
    if (held === undefined) return;
    to.push(JSON.stringify(current()));
    const state = JSON.parse(held);
    const wasOpen = model.embeds.map((embed) => opened.has(embed));
    model.content = state.content;
    model.embeds = state.embeds;
    model.buttons = state.buttons;
    model.embeds.forEach((embed, i) => {
      if (wasOpen[i]) opened.add(embed);
    });
    typing = { owner: null, key: '', at: 0 };
    drawEditor();
    redrawPreview();
    showHistory();
  };
  const undo = () => travel(past, future);
  const redo = () => travel(future, past);
  undoButton.addEventListener('click', undo);
  redoButton.addEventListener('click', redo);
  /** Put a whole message in place of this one, as one step. @param {any} message */
  const replace = (message) => {
    remember();
    const next = modelOf(message);
    model.content = next.content;
    model.embeds = next.embeds;
    model.buttons = next.buttons;
    model.embeds.slice(0, 1).forEach((embed) => opened.add(embed));
    drawEditor();
    redrawPreview();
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
      const now = Date.now();
      if (typing.owner !== owner || typing.key !== key || now - typing.at > TYPING_PAUSE_MS) remember();
      typing = { owner, key, at: now };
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
      remember();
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
      remember();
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
  /**
   * An Upload button beside a picture's link: the file goes to the bot, and its address into the link.
   * @param {Record<string, any>} owner @param {string} key
   */
  const uploader = (owner, key) => {
    const upload = ctx.tools?.upload;
    if (!upload || ctx.disabled) return null;
    const picker = /** @type {HTMLInputElement} */ (
      element('input', { type: 'file', accept: PICTURE_TYPES, class: 'visually-hidden', tabindex: '-1' })
    );
    const press = /** @type {HTMLButtonElement} */ (
      element('button', { type: 'button', class: 'plaque small' }, ['Upload'])
    );
    press.addEventListener('click', () => picker.click());
    picker.addEventListener('change', async () => {
      const file = picker.files?.[0];
      picker.value = '';
      if (!file) return;
      press.disabled = true;
      say('Uploading...');
      /** @type {{ ok: boolean, url?: string, message?: string }} */
      const answer = await upload(file).catch(() => ({ ok: false, message: 'The bot could not be reached.' }));
      press.disabled = false;
      if (!answer.ok || !answer.url) {
        say(answer.message ?? 'The picture was not kept.');
        return;
      }
      remember();
      owner[key] = answer.url;
      drawEditor();
      redrawPreview();
      say('Uploaded.');
    });
    return element('span', { class: 'composer-upload' }, [press, picker]);
  };

  /** @param {any} embed @param {number} i */
  const embedCard = (embed, i) => {
    const at = `${path}.embeds[${i}]`;
    /** @param {string} key @param {string} label @param {{ max: number, multiline?: boolean, placeholder?: string }} opts */
    const part = (key, label, opts) => textBox(label, `${at}.${key}`, embed, key, opts);
    /** @param {string} key @param {string} label */
    const linkPart = (key, label) => {
      const box = part(key, label, { max: LIMITS.url, placeholder: 'https://...' });
      const upload = PICTURE_KEYS.has(key) ? uploader(embed, key) : null;
      if (upload) box.append(upload);
      return box;
    };
    const colourId = `${uid}-colour-${i}`;
    const colour = /** @type {HTMLInputElement} */ (element('input', { id: colourId, type: 'color' }));
    colour.value = /^#[0-9a-fA-F]{6}$/.test(embed.color) ? embed.color : '#8a5a2b';
    colour.disabled = ctx.disabled;
    colour.addEventListener('input', () => {
      const now = Date.now();
      if (typing.owner !== embed || typing.key !== 'color' || now - typing.at > TYPING_PAUSE_MS) remember();
      typing = { owner: embed, key: 'color', at: now };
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

  /** The link buttons under the message. */
  const buttonsCard = () => {
    const rows = model.buttons.map((/** @type {any} */ button, /** @type {number} */ k) => {
      const at = `${path}.buttons[${k}]`;
      return element('div', { class: 'composer-field' }, [
        textBox(`Button ${k + 1} words`, `${at}.label`, button, 'label', { max: LIMITS.buttonLabel }),
        textBox(`Button ${k + 1} emoji`, `${at}.emoji`, button, 'emoji', { max: 64, placeholder: '🎮 or <:name:id>' }),
        textBox(`Button ${k + 1} link`, `${at}.url`, button, 'url', { max: LIMITS.url, placeholder: 'https://...' }),
        element('div', { class: 'acts' }, [
          small('Up', () => move(model.buttons, k, -1), k === 0),
          small('Down', () => move(model.buttons, k, 1), k === model.buttons.length - 1),
          small('Remove button', () => model.buttons.splice(k, 1)),
        ]),
      ]);
    });
    return element('fieldset', { class: 'group' }, [
      element('legend', {}, ['Link buttons']),
      element('p', { class: 'field-help' }, ['Up to 25, five to a row. Each needs a link, and words or an emoji.']),
      ...rows,
      small(
        'Add button',
        () => model.buttons.push({ label: '', emoji: '', url: '' }),
        model.buttons.length >= LIMITS.buttons,
      ),
    ]);
  };

  /**
   * Text put where the person was typing, as if they had typed it: in this drawing's box for that part, or the
   * message's own box once that part is gone.
   * @param {string} text
   */
  const insert = (text) => {
    const spotBox = lastSpot ? boxes.get(lastSpot.owner)?.get(lastSpot.key) : null;
    const box = spotBox ?? /** @type {HTMLTextAreaElement | null} */ (editor.querySelector('textarea'));
    if (!box || box.disabled) return;
    const start = box.selectionStart ?? box.value.length;
    const end = box.selectionEnd ?? start;
    box.value = `${box.value.slice(0, start)}${text}${box.value.slice(end)}`;
    box.setSelectionRange?.(start + text.length, start + text.length);
    typing = { owner: null, key: '', at: 0 };
    box.dispatchEvent(new window.Event('input'));
    box.focus();
  };

  const composer = { ctx, field, current, replace, say };
  function drawEditor() {
    notes.clear();
    boxes = new Map();
    editor.replaceChildren(
      insertTools(ctx, field.vars, insert),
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
      buttonsCard(),
      total,
      jsonTools(composer),
    );
  }

  drawEditor();
  redrawPreview();
  showHistory();
  const box = element('div', { class: 'field message' }, [
    element('p', { class: 'field-label' }, [field.label]),
    ...(field.help ? [element('p', { class: 'field-help' }, [field.help])] : []),
    element('div', { class: 'composer-bar' }, [undoButton, redoButton, messageTools(composer)]),
    toolNote,
    element('div', { class: 'composer' }, [
      editor,
      element('div', { class: 'composer-preview' }, [element('p', { class: 'field-help' }, ['Preview']), previewBox]),
    ]),
    note,
  ]);
  // Undo and redo by keyboard outside the text boxes, where the browser keeps its own undo for the words.
  box.addEventListener('keydown', (/** @type {KeyboardEvent} */ event) => {
    const target = /** @type {HTMLElement} */ (event.target);
    if (!(event.ctrlKey || event.metaKey) || ['INPUT', 'TEXTAREA', 'SELECT'].includes(target?.tagName)) return;
    const key = String(event.key).toLowerCase();
    if (key !== 'z' && key !== 'y') return;
    event.preventDefault();
    if (key === 'y' || event.shiftKey) redo();
    else undo();
  });
  return {
    el: box,
    read: current,
    refresh: redrawPreview,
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
