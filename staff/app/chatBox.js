// The staff page's chat box: World chat's recent lines, read again every CHAT_POLL_MS, and a box that says a red line
// to everyone online, as the game's own /red does, once its sender confirms the line. It reads and sends through the
// tab's staff session; the service checks the member and writes the red line in its audit log. A member whose grants
// hold no red line reads World chat only, and the box to say one is left out.
import { h, fill } from './dom.js';
import { CHAT_POLL_MS, RED_TEXT_MAX, chatRefusalWords, redTextFault, chatLineView, chatPrint, redConfirmWords } from './chatModel.js';

/**
 * @param {{ staff: ReturnType<typeof import('./staffDoor.js').createStaffDoor>, setStatus: (words: string, warn?: boolean) => void, pollMs?: number,
 *   canSayRed?: boolean }} deps
 */
export function createChatBox({ staff, setStatus, pollMs = CHAT_POLL_MS, canSayRed = true }) {
  const lines = h('div', { class: 'chatlines', role: 'log', 'aria-live': 'polite' }, h('p', { class: 'quiet', text: 'Reading World chat.' }));
  const input = h('input', { type: 'text', maxlength: String(RED_TEXT_MAX), placeholder: 'A red line to everyone online', 'aria-label': 'A red line to everyone online' });
  const send = h('button', { class: 'btn danger', type: 'submit' }, 'Send in red');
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

  function draw(list) {
    const print = chatPrint(list);
    if (print === shownPrint) return;
    shownPrint = print;
    // a reader scrolled up to an older line keeps their place; one at the bottom follows the new lines
    const following = lines.scrollTop + lines.clientHeight >= lines.scrollHeight - 8;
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
    if (following) lines.scrollTop = lines.scrollHeight;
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

  // Send in red, or Enter, first shows the line as everyone will read it; it goes out only on the second press, and a
  // change to the words asks again
  form.addEventListener('submit', (event) => {
    event.preventDefault();
    const fault = redTextFault(input.value);
    if (fault) {
      setStatus(fault, true);
      return;
    }
    const text = input.value.trim();
    const sayButton = h('button', { class: 'btn danger', type: 'button' }, 'Say it to everyone');
    sayButton.addEventListener('click', () => {
      fill(confirmSlot);
      sayRed(text);
    });
    fill(confirmSlot, h('div', { class: 'actform', role: 'alert' }, h('span', { text: redConfirmWords(text) }), sayButton, h('button', { class: 'btn', type: 'button', onclick: () => fill(confirmSlot) }, 'Cancel')));
  });
  input.addEventListener('input', () => fill(confirmSlot));

  return {
    el,
    /** Reads World chat now and every pollMs after, until stop. */
    start() {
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
