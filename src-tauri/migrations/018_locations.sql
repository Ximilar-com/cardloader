-- Where cards are kept (boxes, binder pages) by their names, like `collections`: so a box can be made before a
-- card is in it and stays when its last card leaves. Cards still carry the name (`items.location`).
CREATE TABLE locations (name TEXT NOT NULL);
CREATE UNIQUE INDEX locations_name ON locations (lower(name));

INSERT OR IGNORE INTO locations (name)
SELECT MIN(TRIM(location)) FROM items
WHERE TRIM(COALESCE(location, '')) != ''
GROUP BY lower(TRIM(location));
