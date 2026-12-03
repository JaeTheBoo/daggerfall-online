// The Public Test Realm launcher's draw. It holds no state of its own: the shell sends the whole view on every change
// (app/lib/launcherState.cjs viewOf, with the realm's sign-in beside it, app/lib/realmSignIn.cjs), and this paints
// it. Every word reaches the page as text, through textContent and fresh elements, never markup. A button says which
// action it is (data-act, or its view entry); the shell decides what that does.
'use strict';

(() => {
  const bridge = window.daggerLauncher;
  const $ = (id) => document.getElementById(id);
  const el = (tag, cls, text) => {
    const e = document.createElement(tag);
    if (cls) e.className = cls;
    if (text != null) e.textContent = text;
    return e;
  };
  const button = (a, cls) => {
    const b = el('button', `${cls}${a.primary ? ' primary' : ''}`, a.label);
    b.type = 'button';
    if (a.name) b.setAttribute('aria-label', a.name);
    b.addEventListener('click', () => bridge.act(a.id, a.arg));
    return b;
  };
  /** Text written only when it changed: a screen reader reads a region again whose text is replaced. */
  const setText = (node, text) => { if (node.textContent !== text) node.textContent = text; };

  /** A region is rebuilt only when what it shows changed: a button rebuilt under the pointer loses its click. */
  const drawn = new Map();
  const changed = (region, value) => {
    const key = JSON.stringify(value);
    if (drawn.get(region) === key) return false;
    drawn.set(region, key);
    return true;
  };

  /** A path, cut from the left so its end shows; the marks keep its slashes in order. */
  const pathLine = (dir) => {
    const p = el('span', 'path', `‎${dir}‎`);
    p.title = dir;
    return p;
  };

  const ticked = () => $('tick-terms').checked && $('tick-privacy').checked;

  function render(v) {
    const r = v.realm ?? { title: '', stage: 'checking', name: '', said: '', tone: '', ticks: false, canOpen: false };
    document.body.toggleAttribute('data-busy', !!v.busy);
    if (r.title) setText($('title'), r.title);
    setText($('version'), v.version);

    const signedIn = r.stage === 'in';
    const setup = signedIn && v.panel === 'setup';
    $('sign').hidden = signedIn;
    $('setup').hidden = !setup;
    $('go').hidden = !signedIn || setup;

    // the entrance
    $('ticks').hidden = !r.ticks;
    $('discord').disabled = r.stage !== 'out';
    $('more').hidden = r.stage !== 'waiting';
    document.querySelector('.need').hidden = r.stage === 'waiting';
    document.querySelector('[data-act="realm-open"]').disabled = !r.canOpen;

    // the first run's card
    if (v.setup && changed('setup', v.setup)) {
      $('setup-title').textContent = v.setup.title;
      $('setup-detail').textContent = v.setup.detail;
      const found = $('found');
      found.replaceChildren(...v.setup.found.map((f) => {
        const li = el('li');
        const where = el('span', 'where');
        where.append(el('span', 'from', f.from), pathLine(f.dir));
        li.append(where, button({ id: 'use-found', arg: f.index, label: 'Use these files', name: `Use these files - ${f.from}: ${f.dir}`, primary: f.primary }, 'btn small'));
        return li;
      }));
      found.hidden = !v.setup.found.length;
      $('setup-actions').replaceChildren(...v.setup.actions.map((a) => button(a, 'btn small')));
    }

    // Play
    setText($('who'), r.name || 'tester');
    const play = $('play');
    play.disabled = !v.play.enabled;
    setText(play, v.play.label);

    // one line under the door: the sign-in's word first, else the shell's own for a signed-in player
    const said = $('said');
    const line = r.said || (signedIn && !setup && !v.play.enabled ? v.status : '');
    setText(said, line);
    said.className = `said ${r.said ? r.tone : ''}`.trim();

    if (changed('files', v.options.files)) {
      $('files').replaceChildren(v.options.files.path ? pathLine(v.options.files.path) : document.createTextNode(v.options.files.note));
      document.querySelector('[data-act="choose-folder"]').textContent = v.options.files.label;
    }
    setText($('status'), signedIn ? v.detail || '' : '');

    // Enter takes the door's own answer: the Discord button, the card's, or Play once it can be pressed
    const focusKey = `${r.stage}:${setup ? JSON.stringify(v.setup) : ''}:${v.play.enabled}`;
    if (changed('focus', focusKey)) {
      const at = document.activeElement;
      const idle = !at || at === document.body || at.disabled || !at.isConnected || !at.checkVisibility();
      if (!idle) return;
      if (r.stage === 'out') $('discord').focus({ preventScroll: true });
      else if (setup) document.querySelector('#setup .btn.primary')?.focus({ preventScroll: true });
      else if (signedIn && v.play.enabled) play.focus({ preventScroll: true });
    }
  }

  document.addEventListener('click', (e) => {
    const act = e.target.closest('[data-act]');
    if (act && !act.disabled) bridge.act(act.dataset.act);
    const link = e.target.closest('[data-open]');
    if (link) bridge.act('open', link.dataset.open);
  });
  $('discord').addEventListener('click', () => bridge.act('realm-sign-in', ticked()));
  bridge.onView(render);
})();
