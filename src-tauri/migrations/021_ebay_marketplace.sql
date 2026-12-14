-- The eBay site a card's offer is on and the currency of its eBay price (`ebay_price`, and a sale eBay reports);
-- NULL is EBAY_US in US dollars, the only site before.
ALTER TABLE items ADD COLUMN ebay_marketplace TEXT;
ALTER TABLE items ADD COLUMN ebay_currency TEXT;
