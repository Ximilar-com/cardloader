-- Inventory: the collection a card is in (a name the user gave, like its location; NULL = none), and its sale:
-- when it sold, for how much and where, and when it was pulled from where it is kept (NULL while it still has to
-- be: the pick list).
ALTER TABLE items ADD COLUMN collection TEXT;
ALTER TABLE items ADD COLUMN sold_at TEXT;
ALTER TABLE items ADD COLUMN sold_price REAL;
ALTER TABLE items ADD COLUMN sold_currency TEXT;
ALTER TABLE items ADD COLUMN sold_via TEXT;
ALTER TABLE items ADD COLUMN picked_at TEXT;

-- Cards eBay already said were sold: sold there at their listing's price, and shipped long ago.
UPDATE items SET sold_at = updated_at, sold_price = ebay_price, sold_via = 'eBay', picked_at = updated_at
WHERE ebay_status = 'sold';
