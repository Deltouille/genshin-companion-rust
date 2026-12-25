-- What HoYoLAB says of an account's player, from the last sync the player
-- confirmed: the nickname in the game and the profile picture chosen there (its
-- address on HoYoverse's servers). Shown beside the account, never computed
-- with; a sync that brings neither keeps the last ones. Snapshots don't carry
-- it: the next sync brings it back.
CREATE TABLE account_profiles (
    account_id INTEGER PRIMARY KEY REFERENCES accounts (id),
    nickname   TEXT CHECK (nickname IS NULL OR trim(nickname) <> ''),
    picture    TEXT CHECK (picture IS NULL OR picture LIKE 'https://%'),
    synced_at  TEXT NOT NULL CHECK (trim(synced_at) <> '')
) STRICT;
