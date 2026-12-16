-- What the user set for a card's eBay listing apart from the card itself, as JSON (`model::ListingPlan`: the
-- price asked, the condition of an ungraded card). NULL: nothing set.
ALTER TABLE items ADD COLUMN ebay_plan TEXT;
-- The listing as eBay was last sent it, as a fingerprint (`ebay::listing::fingerprint`): one that would be sent
-- differently now has changed since. NULL: not on eBay, or prepared before fingerprints were kept.
ALTER TABLE items ADD COLUMN ebay_sent TEXT;
