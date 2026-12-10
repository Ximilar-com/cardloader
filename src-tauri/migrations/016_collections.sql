-- Collections by their names, so one can be made before a card is in it and stays when its last card leaves.
-- Cards still carry the name (`items.collection`); this is the list the names are chosen from.
CREATE TABLE collections (name TEXT NOT NULL);
CREATE UNIQUE INDEX collections_name ON collections (lower(name));

INSERT OR IGNORE INTO collections (name)
SELECT MIN(TRIM(collection)) FROM items
WHERE TRIM(COALESCE(collection, '')) != ''
GROUP BY lower(TRIM(collection));
