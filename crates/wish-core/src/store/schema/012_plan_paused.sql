-- A plan entry the player paused: kept in the plan, left out of what it costs,
-- what the inventory is shared out over and the resin, until it is resumed.
ALTER TABLE plan_entries ADD COLUMN paused INTEGER NOT NULL DEFAULT 0 CHECK (paused IN (0, 1));
