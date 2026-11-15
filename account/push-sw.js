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
  // An address that only begins like this site's is another site's: the origins are compared whole.
  let own = false;
  try {
    own = new URL(event.notification.data?.url).origin === self.location.origin;
  } catch {
    own = false;
  }
  if (own) event.waitUntil(self.clients.openWindow(event.notification.data.url));
});
