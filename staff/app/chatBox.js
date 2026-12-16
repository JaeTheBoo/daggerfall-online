// The staff page's chat box: World chat's recent lines, read again every CHAT_POLL_MS, and a box that says a red line
// to everyone online, as the game's own /red does, once its sender confirms the line. It reads and sends through the
// tab's staff session; the service checks the member and writes the red line in its audit log. A member whose grants
// hold no red line reads World chat only, and the box to say one is left out.
import { h, fill } from './dom.js';
import { CHAT_POLL_MS, RED_TEXT_MAX, CHAT_FOLLOW_PX, chatRefusalWords, chatLineView, chatPrint, redConfirmWords, scrollFromBottom, redPress } from './chatModel.js';

/**
 * @param {{ staff: ReturnType<typeof import('./staffDoor.js').createStaffDoor>, setStatus: (words: string, warn?: boolean) => void, pollMs?: number,
 *   canSayRed?: boolean }} deps
 */
export function createChatBox({ staff, setStatus, pollMs = CHAT_POLL_MS, canSayRed = true }) {
  const lines = h('div', { class: 'chatlines', role: 'log', 'aria-live': 'polite' }, h('p', { class: 'quiet', text: 'Reading World chat.' }));
  const input = h('input', { type: 'text', maxlength: String(RED_TEXT_MAX), placeholder: 'A red line to everyone online', 'aria-label': 'A red line to everyone online' });
  const send = h('button', { class: 'btn danger', type: 'submit', hint: 'Shows the line as players will read it. Press again, or Enter, to say it in red to every player online.' }, 'Send in red');
  const form = h('form', { class: 'chatsend' }, input, send);
  const confirmSlot = h('div', { class: 'chatconfirm' });
  const state = h('span', { class: 'dim' });
  const el = h(
    'section',
    { class: 'card chatbox' },
    h('header', null, h('h2', { text: 'World chat' }), state),
    h('div', { class: 'body' }, lines, ...(canSayRed ? [form, confirmSlot] : [])),
  );
  let timer = 0;
  let shownPrint = '';
  // How far above the newest line the reader stands. A box moved in the page loses its scroll, and the Characters tab
  // moves this one at every change of view, so the distance is kept here and put back.
  let fromBottom = 0;
  const laidOut = () => lines.isConnected && lines.clientHeight > 0;
  lines.addEventListener('scroll', () => {
    if (laidOut()) fromBottom = scrollFromBottom(lines);
  });
  /** Puts the reader back where they stood: at the newest line, or as far above it as before. */
  function pin() {
    if (!laidOut()) return;
    lines.scrollTop = fromBottom <= CHAT_FOLLOW_PX ? lines.scrollHeight : Math.max(0, lines.scrollHeight - lines.clientHeight - fromBottom);
  }
  // shown again after a fold or another tab: no move of the box says so, but its size does
  if (typeof ResizeObserver === 'function') new ResizeObserver(() => pin()).observe(lines);

  function draw(list) {
    const print = chatPrint(list);
    if (print === shownPrint) return;
    shownPrint = print;
    // a reader scrolled up to an older line keeps their place; one at the bottom follows the new lines
    const following = fromBottom <= CHAT_FOLLOW_PX;
    const rows = list.map((line) => {
      const view = chatLineView(line);
      return h(
        'div',
        { class: `chatline${view.red ? ' red' : ''}` },
        h('time', { text: view.when }),
        view.who ? h('b', { text: `${view.who}:` }) : null,
        h('span', { text: view.text }),
      );
    });
    fill(lines, ...(rows.length ? rows : [h('p', { class: 'quiet', text: 'Nobody has said anything in World chat lately.' })]));
    if (following) pin();
    else if (laidOut()) fromBottom = scrollFromBottom(lines);
  }

  async function load({ poll = true } = {}) {
    const answer = await staff.call('/v1/staff/chat/world', poll ? { poll: true } : {});
    if (!answer.ok) {
      state.textContent = chatRefusalWords(answer.error);
      return;
    }
    state.textContent = '';
    draw(Array.isArray(answer.data?.lines) ? answer.data.lines : []);
  }

  /** Says the line the member confirmed, as it stood when they confirmed it. @param {string} text */
  async function sayRed(text) {
    send.disabled = true;
    const answer = await staff.call('/v1/staff/chat/red', { text });
    send.disabled = false;
    if (!answer.ok) {
      setStatus(chatRefusalWords(answer.error), true);
      return;
    }
    input.value = '';
    setStatus('Said in red to everyone online.');
    await load({ poll: false });
  }

  // Send in red, or Enter, first shows the line as everyone will read it; it goes out only on the second press, Enter
  // included, and a change to the words asks again. Escape takes the question back.
  /** The line the question shows while it stands, or ''. */
  let asking = '';
  const stopAsking = () => {
    asking = '';
    fill(confirmSlot);
  };
  const sayAsked = () => {
    const text = asking;
    stopAsking();
    sayRed(text);
  };
  form.addEventListener('submit', (event) => {
    event.preventDefault();
    const press = redPress(input.value, asking);
    if (press.fault) {
      setStatus(press.fault, true);
      return;
    }
    if (press.say) {
      sayAsked();
      return;
    }
    asking = press.text;
    const sayButton = h('button', { class: 'btn danger', type: 'button', hint: 'Says this line in red to every player online, with no name.', onclick: sayAsked }, 'Say it to everyone');
    const cancel = h('button', { class: 'btn', type: 'button', hint: 'Sends nothing.', onclick: stopAsking }, 'Cancel');
    fill(confirmSlot, h('div', { class: 'actform', role: 'alert' }, h('span', { text: redConfirmWords(asking) }), sayButton, cancel, h('span', { class: 'dim', text: 'Enter says it. Esc cancels.' })));
  });
  input.addEventListener('input', stopAsking);
  input.addEventListener('keydown', (event) => {
    if (event.key === 'Escape' && asking) {
      event.preventDefault();
      stopAsking();
    }
  });

  return {
    el,
    pin,
    /** Reads World chat now and every pollMs after, until stop. */
    start() {
      pin();
      if (timer) return;
      load({ poll: false });
      timer = setInterval(() => load(), pollMs);
    },
    stop() {
      clearInterval(timer);
      timer = 0;
    },
  };
}
