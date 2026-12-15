-- When a card's eBay listing starts (RFC 3339, UTC), for one published to go live later: the card is `scheduled`
-- until eBay says the listing is live. NULL = it went live when it was published.
ALTER TABLE items ADD COLUMN ebay_starts_at TEXT;
