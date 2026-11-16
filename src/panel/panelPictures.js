// @ts-check
// A server's uploaded pictures on the panel: each shown small with its size, a button to copy its address for any
// image link, and, for managers, uploading another and removing one. The bot keeps them and decides who may.

import { element } from './panelDom.js';

/** Bytes as people read them. @param {number} bytes */
export const sizeWords = (bytes) =>
  bytes >= 1024 * 1024 ? `${(bytes / 1024 / 1024).toFixed(1)} MB` : `${Math.max(1, Math.round(bytes / 1024))} KB`;

/**
 * The pictures section: it loads itself, and loads again after each change.
 * @param {import('./panelApi.js').PanelApi} api @param {string} guildId @param {boolean} canEdit
 */
export function picturesSection(api, guildId, canEdit) {
  const status = element('p', { class: 'status', role: 'status' });
  const usage = element('p', { class: 'small' });
  const grid = element('div', { class: 'pictures' });
  /** @param {string} words */
  const say = (words) => {
    status.textContent = words;
  };
  /** @param {string} label @param {() => void} act */
  const small = (label, act) => {
    const node = /** @type {HTMLButtonElement} */ (
      element('button', { type: 'button', class: 'plaque small' }, [label])
    );
    node.addEventListener('click', act);
    return node;
  };

  async function load() {
    const answer = await api.call('GET', `/v1/panel/g/${guildId}/media`);
    if (!answer.ok) {
      say(answer.body?.message ?? `The bot answered ${answer.status}.`);
      return;
    }
    const files = /** @type {Array<{ id: string, url: string, bytes: number, at: number }>} */ (answer.body.files);
    const total = files.reduce((n, file) => n + file.bytes, 0);
    usage.textContent = `${files.length} of ${answer.body.filesMax} pictures, ${sizeWords(total)} of ${sizeWords(answer.body.bytesMax)}.`;
    grid.replaceChildren(
      ...(files.length
        ? files.map((file) =>
            element('figure', { class: 'picture' }, [
              element('img', { src: file.url, alt: '', loading: 'lazy', referrerpolicy: 'no-referrer' }),
              element('figcaption', { class: 'small' }, [
                `${sizeWords(file.bytes)}, ${new Date(file.at * 1000).toLocaleDateString()}`,
              ]),
              element('div', { class: 'acts' }, [
                small('Copy link', () => {
                  const clip = typeof navigator !== 'undefined' ? navigator.clipboard : undefined;
                  if (!clip) {
                    say(file.url);
                    return;
                  }
                  clip.writeText(file.url).then(
                    () => say('Copied. Paste it into any image link.'),
                    () => say(file.url),
                  );
                }),
                ...(canEdit
                  ? [
                      small('Remove', async () => {
                        const done = await api.call('DELETE', `/v1/panel/g/${guildId}/media/${file.id}`);
                        say(done.body?.message ?? `The bot answered ${done.status}.`);
                        await load();
                      }),
                    ]
                  : []),
              ]),
            ]),
          )
        : [element('p', {}, ['No pictures yet.'])]),
    );
  }

  const parts = [usage];
  if (canEdit) {
    const picker = /** @type {HTMLInputElement} */ (
      element('input', {
        id: 'picture-file',
        type: 'file',
        accept: 'image/png,image/jpeg,image/gif,image/webp',
        class: 'visually-hidden',
      })
    );
    picker.addEventListener('change', async () => {
      const file = picker.files?.[0];
      picker.value = '';
      if (!file) return;
      say('Uploading...');
      const done = await api.call('POST', `/v1/panel/g/${guildId}/media`, file);
      say(done.body?.message ?? `The bot answered ${done.status}.`);
      await load();
    });
    parts.push(
      element('p', { class: 'small' }, ['PNG, JPEG, GIF or WebP, up to 8 MB. Anyone with a link can see the picture.']),
      element('div', { class: 'acts' }, [small('Upload a picture', () => picker.click()), picker]),
    );
  }
  load();
  return element('div', {}, [...parts, status, grid]);
}
