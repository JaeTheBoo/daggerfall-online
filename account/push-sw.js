// The Account page's service worker: it shows a notification when the account service pushes one to this browser,
// and opens the site when the notification is pressed. It caches nothing and answers no page's requests.
const WORDS = { title: 'DFO Online', 'appeal-answered': 'Your appeal was answered.' };

self.addEventListener('push', (event) => {
  let said = {};
  try {
    said = event.data.json();
  } catch {
    said = {};
  }
  // a push that carries nothing a notice can be made of is shown as the plain notice, never as an error
  if (!said || typeof said !== 'object') said = {};
  event.waitUntil(
    (async () => {
      let words = WORDS;
      try {
        // the page wrote the reader's own words here when it subscribed
        const kept = await (await caches.open('dfo-push')).match('push-words');
        if (kept) words = { ...WORDS, ...(await kept.json()) };
      } catch {
        words = WORDS;
      }
      const body = typeof said.kind === 'string' && typeof words[said.kind] === 'string' ? words[said.kind] : '';
      await self.registration.showNotification(String(words.title), { body, tag: String(said.kind ?? 'notice'), data: { url: said.url } });
    })(),
  );
});

self.addEventListener('notificationclick', (event) => {
  event.notification.close();
  // The address is read against this worker's own page, so one the service sent without the site's name still
  // opens. An address that only begins like this site's is another site's: the origins are compared whole, and
  // anything else opens the Account page itself.
  let to = self.registration.scope;
  try {
    const asked = new URL(event.notification.data?.url ?? './', self.registration.scope);
    if (asked.origin === self.location.origin) to = asked.href;
  } catch {
    to = self.registration.scope;
  }
  event.waitUntil(self.clients.openWindow(to));
});
