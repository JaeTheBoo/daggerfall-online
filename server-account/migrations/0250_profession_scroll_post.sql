-- The Alchemy letter: every registered account standing when this runs is sent one Profession Scroll in a letter from
-- the server's post. Its reader claims it into the online character they are playing. An account made after is not
-- sent it. The words and the record are frozen in tools/sendServerPost.mjs (`--migration profession-scroll` prints
-- this statement), and test/server/profession_scroll_post.test.js holds the two equal. INSERT OR IGNORE over the
-- one-a-send index, so a second run sends nothing.
INSERT OR IGNORE INTO server_post (id, to_id, batch, sender, subject, body, item, sent_at)
SELECT lower(hex(randomblob(12))), p.id, 'alchemy-profession-scroll', 'The DFO Team', 'A free Profession Scroll', 'With the introduction of Alchemy, we are giving all players one free Profession Scroll. Use it to change your professions as you wish with the new profession.

Claim it while you play the character who will read it. It cannot be traded.

With love,
The DFO Team', '{"group":"UselessItems2","templateIndex":2100,"name":"Profession Scroll","value":0,"maxCondition":1,"currentCondition":1,"stackCount":1}', CAST(strftime('%s', 'now') AS INTEGER)
FROM players p WHERE p.handle IS NOT NULL;
