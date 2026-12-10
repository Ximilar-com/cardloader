-- The colour of a location's (box's) badge, as a collection has one: NULL = the plain one.
ALTER TABLE locations ADD COLUMN color TEXT;
