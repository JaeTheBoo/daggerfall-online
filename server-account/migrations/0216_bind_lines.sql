-- An heir's realm parent is only the character bound to its line and person (src/realm.js realmParentOf). A birth binds
-- its character (createRealm); a founder founded at a load and a character that came through customs were never bound.
-- Each such character is bound here to the one stored person of its own account that names it by characterId: when no
-- other person names it, no other person of that line has that id, and no character is bound to that line and person.
-- The lines as stored now; a line written later binds nothing.
CREATE TABLE line_bind_people (player TEXT NOT NULL, line TEXT NOT NULL, entry TEXT NOT NULL);
INSERT INTO line_bind_people (player, line, entry)
  SELECT l.player, l.id, p.value
  FROM lineages l, json_each(CASE WHEN json_valid(l.record) THEN l.record ELSE '{}' END, '$.people') p
  WHERE p.type = 'object';
CREATE TABLE line_bind_named (player TEXT NOT NULL, line TEXT NOT NULL, person INTEGER NOT NULL, char_id TEXT);
INSERT INTO line_bind_named (player, line, person, char_id)
  SELECT player, line, json_extract(entry, '$.id'),
    CASE json_type(entry, '$.characterId') WHEN 'text' THEN json_extract(entry, '$.characterId') END
  FROM line_bind_people
  WHERE json_type(entry, '$.id') = 'integer' AND json_extract(entry, '$.id') >= 0;
CREATE INDEX line_bind_named_char ON line_bind_named (player, char_id);
CREATE INDEX line_bind_named_person ON line_bind_named (player, line, person);
CREATE TABLE line_bind_sole (char_id TEXT PRIMARY KEY, line TEXT NOT NULL, person INTEGER NOT NULL);
INSERT INTO line_bind_sole (char_id, line, person)
  SELECT r.id, n.line, n.person
  FROM line_bind_named n JOIN realm_characters r ON r.player = n.player AND r.id = n.char_id
  WHERE r.lineage_id IS NULL
    AND (SELECT COUNT(*) FROM line_bind_named m WHERE m.player = n.player AND m.char_id = n.char_id) = 1
    AND (SELECT COUNT(*) FROM line_bind_named m
      WHERE m.player = n.player AND m.line = n.line AND m.person = n.person) = 1
    AND NOT EXISTS (SELECT 1 FROM realm_characters b
      WHERE b.player = n.player AND b.lineage_id = n.line AND b.person_id = n.person);
UPDATE realm_characters
SET lineage_id = (SELECT s.line FROM line_bind_sole s WHERE s.char_id = realm_characters.id),
  person_id = (SELECT s.person FROM line_bind_sole s WHERE s.char_id = realm_characters.id)
WHERE id IN (SELECT char_id FROM line_bind_sole);
DROP TABLE line_bind_sole;
DROP TABLE line_bind_named;
DROP TABLE line_bind_people;
