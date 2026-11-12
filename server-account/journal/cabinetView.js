// @ts-check
// The Courier's Cabinet, as a cabinet: a shelf for each kind, each ware a card with its wax seal, a ribbon on what is
// yours. A ware is bought by pressing its seal and holding it while the wax ring fills (or, by keyboard, Enter twice),
// so a passing click never spends Seals. The purchase is the router's own press (pdaCabinet.js), as in Discord.
import { ask, AskError } from './api.js';
import { escapeHtml } from './md.js';
import { localUrl } from './render.js';
import { sounds } from './sound.js';
import { wordsFor } from './words.js';

/** How long a seal is held to buy, ms. */
const HOLD_MS = 1100;
const grouped = (/** @type {number} */ n) => Number(n).toLocaleString('en-US');

/**
 * The Cabinet, mounted on the chapter's page. Answers its unmount.
 * @param {HTMLElement} host @param {{ onSeals?: (n: number) => void }} [o]
 */
export function mountCabinet(host, o = {}) {
  host.innerHTML = '<div class="cabinet"><p class="margin">Loading the Cabinet…</p></div>';
  const root = /** @type {HTMLElement} */ (host.firstElementChild);
  /** @type {any} */
  let cab = null;
  let alive = true;
  let buying = false;

  async function load() {
    try {
      cab = await ask('cabinet');
    } catch (e) {
      root.innerHTML = `<p class="margin">${escapeHtml(e instanceof AskError ? wordsFor(e.body?.error) : 'The Cabinet could not load. Try again later.')}</p>`;
      return;
    }
    if (alive) draw();
  }

  function draw() {
    const shelves = cab.kinds
      .map((/** @type {any} */ k) => {
        const wares = cab.wares.filter((/** @type {any} */ w) => w.kind === k.key);
        return `<section class="shelf ink"><header><h3>${escapeHtml(k.label)}</h3><p>${escapeHtml(k.what)}</p></header><div class="wares">${wares
          .map((/** @type {any} */ w) => {
            const short = !w.held && w.price > cab.seals;
            const art = localUrl(w.art);
            return `<article class="ware${w.held ? ' held' : ''}${short ? ' short' : ''}${w.set ? ' set' : ''}" data-id="${escapeHtml(w.id)}" tabindex="0" aria-label="${escapeHtml(w.name)}">
              <div class="ware-seal">${art ? `<img src="${escapeHtml(art)}" alt="" draggable="false">` : '<span class="seal-blank"></span>'}<svg class="hold-ring" viewBox="0 0 100 100" aria-hidden="true"><circle cx="50" cy="50" r="46"/></svg></div>
              <div class="ware-name">${escapeHtml(w.name)}</div>
              <div class="ware-look">${escapeHtml(w.look)}</div>
              <div class="ware-price">${w.held ? 'Yours' : `${grouped(w.price)} ${escapeHtml(cab.word)}${w.price < w.seals ? ` <s>${grouped(w.seals)}</s>` : ''}`}</div>
              ${w.held ? '<div class="ribbon">Yours</div>' : `<div class="ware-hint">${short ? `You need ${grouped(w.price - cab.seals)} more Seals` : 'Press and hold the seal to buy'}</div>`}
            </article>`;
          })
          .join('')}</div></section>`;
      })
      .join('');
    root.innerHTML = `<div class="purse ink"><span class="purse-seal" aria-hidden="true"></span><strong>${grouped(cab.seals)}</strong> ${escapeHtml(cab.word)}<small>Earn Seals at sea and on expeditions. Seals cannot be bought or traded.</small></div>${shelves}<p class="margin ink">All items are cosmetic. They unlock for all your characters at once, and a letter arrives in your mailbox in the game.</p>`;
    for (const card of root.querySelectorAll('.ware')) wire(/** @type {HTMLElement} */ (card));
  }

  /** A card's seal held to buy, or its keyboard's two presses. @param {HTMLElement} card */
  function wire(card) {
    const w = cab.wares.find((/** @type {any} */ x) => x.id === card.dataset.id);
    if (!w || w.held || w.price > cab.seals) return;
    const seal = /** @type {HTMLElement} */ (card.querySelector('.ware-seal'));
    let t0 = 0;
    let raf = 0;
    const stop = () => {
      cancelAnimationFrame(raf);
      card.style.setProperty('--hold', '0');
      card.classList.remove('holding');
    };
    const step = (/** @type {number} */ t) => {
      const k = Math.min(1, (t - t0) / HOLD_MS);
      card.style.setProperty('--hold', k.toFixed(3));
      if (k >= 1) {
        stop();
        buy(w, card);
      } else raf = requestAnimationFrame(step);
    };
    seal.addEventListener('pointerdown', (e) => {
      if (buying) return;
      e.preventDefault();
      seal.setPointerCapture(e.pointerId);
      card.classList.add('holding');
      t0 = performance.now();
      raf = requestAnimationFrame(step);
    });
    for (const ev of ['pointerup', 'pointercancel', 'pointerleave']) seal.addEventListener(ev, stop);
    let armed = 0;
    card.addEventListener('keydown', (e) => {
      if (e.key !== 'Enter' && e.key !== ' ') return;
      e.preventDefault();
      if (performance.now() - armed < 4000) {
        armed = 0;
        buy(w, card);
        return;
      }
      armed = performance.now();
      const hint = card.querySelector('.ware-hint');
      if (hint) hint.textContent = `Press again to buy for ${grouped(w.price)} ${cab.word}`;
    });
  }

  /** The purchase: the router's press, then the cabinet read again. @param {any} w @param {HTMLElement} card */
  async function buy(w, card) {
    if (buying) return;
    buying = true;
    card.classList.add('stamping');
    sounds.seal();
    try {
      const a = await ask('press', { id: `pda:cabinet:buy:${w.id}` });
      const said = JSON.stringify(a.components ?? []);
      if (/You bought/.test(said)) {
        sounds.coin();
        card.classList.add('bought');
      }
    } catch {
      /* the cabinet read again says how it stands */
    } finally {
      buying = false;
      await new Promise((r) => setTimeout(r, 650));
      if (alive) {
        await load();
        o.onSeals?.(cab?.seals ?? 0);
      }
    }
  }

  load();
  return () => {
    alive = false;
  };
}
