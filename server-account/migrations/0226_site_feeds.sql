-- The website's two public feeds.
--
-- site_news: one row a release, written by the operator's workflow (tools/siteNews.mjs) and read by the News page.
-- No route writes it. `notes` is the release's patch notes as the release prints them; `told` is set once the
-- Discord news channel has been told of it.
CREATE TABLE IF NOT EXISTS site_news (
  id        TEXT PRIMARY KEY,
  at        INTEGER NOT NULL,
  update_no TEXT,
  title     TEXT NOT NULL,
  notes     TEXT NOT NULL,
  told      INTEGER NOT NULL DEFAULT 0
);
CREATE INDEX IF NOT EXISTS idx_site_news_at ON site_news (at DESC);

-- site_status: one row every five minutes, written by the service's clock: how long the database took to answer,
-- whether the relay answered (1 yes, 0 no, 2 not asked), and how many registered accounts were at play. A five
-- minutes with no row is time the service could not write one. Rows are swept after ninety days.
CREATE TABLE IF NOT EXISTS site_status (
  bucket INTEGER PRIMARY KEY,
  db_ms  INTEGER NOT NULL,
  relay  INTEGER NOT NULL,
  online INTEGER NOT NULL DEFAULT 0
);
