// Marketplaces: every card as its eBay listing, in one table, whatever sessions the cards are of. It is the
// Cards page's table with the listing's columns, typed over in the row (`CardsView`).

import { CardsView } from "./CardsPage";

export default function MarketplacesPage() {
  return <CardsView layout="listings" />;
}
