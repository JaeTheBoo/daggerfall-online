-- The Broker's Panoply piece is one character's (server-account/src/panoplyServed.js): `ci` is the realm character whose
-- home first proved the week's piece, and no other character of the account can prove it after. Null until then.
ALTER TABLE eg_sink ADD COLUMN ci TEXT;
