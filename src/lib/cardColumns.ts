// The columns of the tables of cards: the Cards page's and the Marketplaces page's (each card as its eBay
// listing). Which there are, which each table offers and shows until the user chooses (`settings.cardColumns`,
// `settings.listingColumns`), and what the chooser calls them.

import { t } from "../i18n";
import type { CardLayout } from "./api";

/** Every column besides the card itself, in the order a table shows them. */
export const CARD_COLUMNS = [
  "title",
  "set",
  "year",
  "collection",
  "location",
  "session",
  "category",
  "specifics",
  "condition",
  "match",
  "price",
  "ebay",
  "listPrice",
  "offers",
  "shipping",
  "sku",
  "grade",
  "slab",
  "sold",
  "listing",
  "status",
] as const;
export type CardColumn = (typeof CARD_COLUMNS)[number];

/** The columns that say how a card is listed on eBay: they need its listing (`api.ebayPreviewCards`). */
export const NEED_LISTING: CardColumn[] = ["title", "category", "specifics", "condition", "listPrice", "listing"];

/** The columns each table has to choose from. */
export const COLUMNS_OF: Record<CardLayout, CardColumn[]> = {
  cards: CARD_COLUMNS.filter((c) =>
    ["set", "collection", "location", "session", "match", "price", "ebay", "grade", "slab", "sold", "status"].includes(
      c,
    ),
  ),
  listings: CARD_COLUMNS.filter((c) => !["match", "grade", "slab", "sold", "status"].includes(c)),
};

/** What each table shows until the user chooses. */
export const USUAL_COLUMNS: Record<CardLayout, CardColumn[]> = {
  cards: ["set", "collection", "match", "price", "grade", "status"],
  listings: ["title", "category", "condition", "listPrice", "offers", "listing"],
};

/** The columns to show for what the settings keep: the ones this version's table has, in the table's order. */
export function cardColumns(stored: string[] | null | undefined, layout: CardLayout = "cards"): CardColumn[] {
  if (!stored) return USUAL_COLUMNS[layout];
  return COLUMNS_OF[layout].filter((c) => stored.includes(c));
}

/** A column's name in the chooser. A function: the language is read when it is shown. The table of listings has
 * two prices, so the card's own is called that there. */
export function cardColumnLabel(column: CardColumn, layout: CardLayout = "cards"): string {
  switch (column) {
    case "title":
      return t("inventory.columns.listingTitle");
    case "set":
      return t("sessions.table.setNo");
    case "year":
      return t("inventory.columns.year");
    case "collection":
      return t("inventory.collection.label");
    case "location":
      return t("inventory.location.label");
    case "session":
      return t("inventory.columns.session");
    case "category":
      return t("inventory.columns.category");
    case "specifics":
      return t("inventory.columns.specifics");
    case "condition":
      return t("inventory.columns.condition");
    case "match":
      return t("sessions.table.match");
    case "price":
      return layout === "listings" ? t("inventory.columns.cardPrice") : t("sessions.table.price");
    case "ebay":
      return t("inventory.columns.ebay");
    case "listPrice":
      return t("inventory.columns.listPrice");
    case "offers":
      return t("inventory.columns.offers");
    case "shipping":
      return t("inventory.columns.shipping");
    case "sku":
      return t("inventory.columns.sku");
    case "grade":
      return t("sessions.table.grade");
    case "slab":
      return t("sessions.table.slab");
    case "sold":
      return t("inventory.columns.sold");
    case "listing":
      return t("inventory.columns.listing");
    case "status":
      return t("sessions.table.status");
  }
}
