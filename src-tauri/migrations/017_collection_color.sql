-- The colour of a collection's badge: one of the names the UI knows (`COLLECTION_COLORS`), NULL = the plain one.
ALTER TABLE collections ADD COLUMN color TEXT;
