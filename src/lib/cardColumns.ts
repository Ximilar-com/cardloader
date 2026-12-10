// The columns of the Cards page's table: which there are, which are shown until the user chooses
// (`settings.cardColumns`), and what the chooser calls them.

import { t } from "../i18n";

/** Every column besides the card itself, in the order the table shows them. */
export const CARD_COLUMNS = [
  "set",
  "collection",
  "location",
  "session",
  "match",
  "price",
  "ebay",
  "grade",
  "slab",
  "sold",
  "status",
] as const;
export type CardColumn = (typeof CARD_COLUMNS)[number];

/** What the table shows until the user chooses. */
export const USUAL_CARD_COLUMNS: CardColumn[] = ["set", "collection", "match", "price", "grade", "status"];

/** The columns to show for what the settings keep: the ones this version knows, in the table's order. */
export function cardColumns(stored: string[] | null | undefined): CardColumn[] {
  if (!stored) return USUAL_CARD_COLUMNS;
  return CARD_COLUMNS.filter((c) => stored.includes(c));
}

/** A column's name in the chooser. A function: the language is read when it is shown. */
export function cardColumnLabel(column: CardColumn): string {
  switch (column) {
    case "set":
      return t("sessions.table.setNo");
    case "collection":
      return t("inventory.collection.label");
    case "location":
      return t("inventory.location.label");
    case "session":
      return t("inventory.columns.session");
    case "match":
      return t("sessions.table.match");
    case "price":
      return t("sessions.table.price");
    case "ebay":
      return t("inventory.columns.ebay");
    case "grade":
      return t("sessions.table.grade");
    case "slab":
      return t("sessions.table.slab");
    case "sold":
      return t("inventory.columns.sold");
    case "status":
      return t("sessions.table.status");
  }
}
