// @ts-check
// The Eltheric Ocean as a page of the journal in Discord's messages: the captain's ledger (the ship at sea, the fleet
// to sail from), the day's bounties and the log. The sea itself is sailed in the journal's Activity
// (Journal-Activity.md), whose chart, fights and isles need the hand; this page opens it where Discord will.
import { frame } from './pdaFrame.js';
import { text, button, STYLE, divider, md } from './pdaUi.js';
import { seaLedger } from './seaJournal.js';
import { stateOf } from './pdaTerminal.js';

const gauge = (/** @type {number} */ now, /** @type {number} */ max) => (max > 0 ? `${now}/${max}` : '-');

/** The ledger page. @param {any} who */
async function seaPage(who) {
  const st = await seaLedger(who.ctx, who);
  const on = (await stateOf(who.ctx.db, 'activity')) === '1';
  const open = on ? [button('Open the journal', 'open:activity', { style: STYLE.PRIMARY })] : [];
  const later = on ? '-# Sail her from the journal itself: the chart, the fights and the isles are there.' : '-# The sea is sailed in the journal’s Activity inside Discord, once it is turned on.';
  if ('error' in st) return frame(who, 'sea', [text(st.error === 'no-character' ? 'Your account has no online character yet.' : 'The ship’s papers could not be read just now.')], { actions: open });
  const c = st.captain;
  if (!c) {
    const ships = (st.fleet ?? []).map((/** @type {any} */ s) => `**${md(s.ship.name, 24)}** · ${s.ship.kind} · hull ${gauge(s.ship.now.hull, s.ship.max.hull)}, hands ${gauge(s.ship.now.crew, s.ship.max.crew)}, stores ${s.ship.stores}`);
    return frame(who, 'sea', [text(`### Your fleet\n${ships.length ? ships.join('\n') : 'No ship of your fleet can fight: a rowboat stays ashore.'}\n**Seals:** ${st.seals ?? 0}`), text(later)], { actions: open });
  }
  const w = c.waters;
  const bounties = (st.bounties ?? []).map((/** @type {any} */ b) => `${b.paid ? '✓' : b.done ? '•' : '○'} ${b.words} (${b.have}/${b.count}, ${b.seals} Seals)`);
  const log = (st.log ?? []).slice(0, 8).map((/** @type {any} */ l) => `-# ${md(l.words, 160)}${l.seals ? ` (+${l.seals})` : ''}`);
  return frame(
    who,
    'sea',
    [
      text(`### ${md(c.ship.name, 24)}\n${c.ship.kind} · ${w.bandName}, ${w.leagues} leagues west of the Veil${w.peace ? ' · in the peace' : ''}\nHull ${gauge(c.now.hull, c.ship.max.hull)} · canvas ${gauge(c.now.sail, c.ship.max.sail)} · hands ${gauge(c.now.crew, c.ship.max.crew)} · stores ${c.stores}\n${c.state === 'battle' ? '**The guns are run out.**' : c.state === 'ashore' ? '**Ashore.**' : c.at.moving ? 'Under way.' : 'At anchor.'} Won ${c.wins}, lost ${c.losses}. **Seals:** ${st.seals ?? 0}`),
      divider(),
      text(`**Today’s bounties**\n${bounties.join('\n')}`),
      ...(log.length ? [text(`**The log**\n${log.join('\n')}`)] : []),
      text(later),
    ],
    { actions: [...open, button('Refresh', 'pda:sea:refresh')] },
  );
}

export const seaPda = {
  key: 'sea',
  /** @param {any} who */
  screen: (who) => seaPage(who),
  acts: {
    /** @param {any} who */
    refresh: (who) => seaPage(who),
  },
};
