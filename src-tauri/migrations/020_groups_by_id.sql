-- Collections and locations (boxes) become rows a card refers to by id, instead of names written on every card:
-- a new name, a colour or a deletion changes one row. `items.collection` and `items.location` (the names) give
-- way to `collection_id` and `location_id`, and a session's `options.collection` / `location` to `collectionId`
-- / `locationId`.
BEGIN;

CREATE TABLE collections_by_id (
    id INTEGER PRIMARY KEY,
    name TEXT NOT NULL UNIQUE COLLATE NOCASE,
    color TEXT
);
INSERT OR IGNORE INTO collections_by_id (name, color) SELECT TRIM(name), color FROM collections ORDER BY rowid;
INSERT OR IGNORE INTO collections_by_id (name)
SELECT TRIM(collection) FROM items WHERE TRIM(COALESCE(collection, '')) != '' ORDER BY id;
INSERT OR IGNORE INTO collections_by_id (name)
SELECT TRIM(json_extract(options, '$.collection')) FROM sessions
WHERE TRIM(COALESCE(json_extract(options, '$.collection'), '')) != '';
DROP TABLE collections;
ALTER TABLE collections_by_id RENAME TO collections;

CREATE TABLE locations_by_id (
    id INTEGER PRIMARY KEY,
    name TEXT NOT NULL UNIQUE COLLATE NOCASE,
    color TEXT
);
INSERT OR IGNORE INTO locations_by_id (name, color) SELECT TRIM(name), color FROM locations ORDER BY rowid;
INSERT OR IGNORE INTO locations_by_id (name)
SELECT TRIM(location) FROM items WHERE TRIM(COALESCE(location, '')) != '' ORDER BY id;
INSERT OR IGNORE INTO locations_by_id (name)
SELECT TRIM(json_extract(options, '$.location')) FROM sessions
WHERE TRIM(COALESCE(json_extract(options, '$.location'), '')) != '';
DROP TABLE locations;
ALTER TABLE locations_by_id RENAME TO locations;

ALTER TABLE items ADD COLUMN collection_id INTEGER REFERENCES collections (id) ON DELETE SET NULL;
ALTER TABLE items ADD COLUMN location_id INTEGER REFERENCES locations (id) ON DELETE SET NULL;
UPDATE items SET collection_id = (SELECT id FROM collections WHERE name = TRIM(items.collection))
WHERE TRIM(COALESCE(collection, '')) != '';
UPDATE items SET location_id = (SELECT id FROM locations WHERE name = TRIM(items.location))
WHERE TRIM(COALESCE(location, '')) != '';
ALTER TABLE items DROP COLUMN collection;
ALTER TABLE items DROP COLUMN location;
CREATE INDEX items_collection ON items (collection_id);
CREATE INDEX items_location ON items (location_id);

UPDATE sessions SET options = json_remove(
    json_set(options, '$.collectionId',
        (SELECT id FROM collections WHERE name = TRIM(json_extract(sessions.options, '$.collection')))),
    '$.collection')
WHERE json_extract(options, '$.collection') IS NOT NULL;
UPDATE sessions SET options = json_remove(
    json_set(options, '$.locationId',
        (SELECT id FROM locations WHERE name = TRIM(json_extract(sessions.options, '$.location')))),
    '$.location')
WHERE json_extract(options, '$.location') IS NOT NULL;

COMMIT;
