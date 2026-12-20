// Typed wrappers around the Rust commands (src-tauri/src/commands.rs) and the shapes they return
// (src-tauri/src/model.rs, serialized camelCase).

import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";

export type SourceKind = "folder" | "watch_folder" | "scanner" | "csv";

/** What importing a CSV would bring in. */
export interface CsvPreview {
  rows: number;
  /** Rows naming a card: imported as identified cards. */
  cards: number;
  cardsWithImages: number;
  /** Rows with only an image: analysed when the session runs. */
  images: number;
  skipped: number;
  missingImages: number;
  /** "Header → field" for the understood columns. */
  columns: string[];
}
export type IdMode = "auto" | "tcg" | "sport" | "comics" | "slab";
/** What identifies the cards: the Ximilar API, a vision language model on this computer, an AI agent connected over
 * MCP that reads the cards' pictures, or an LLM service asked over its API with the user's key. */
export type Engine = "ximilar" | "local" | "agent" | "llm";
/** The services behind `llm`. */
export type LlmService = "openai" | "claude" | "openrouter";
/** A model of a service that can read cards. */
export interface LlmModel {
  id: string;
  name: string;
}
export type GradingMode = "off" | "condition" | "grade" | "centering";
/** Where identified cards' prices come from: none, Ximilar's price statistics (with its identification), the card's
 * active eBay listings, or an AI agent over MCP. `ebay` counts every listing found; with `ebay_local` the local
 * model, and with `ebay_agent` the agent, first keeps the listings that are the card. */
export type Prices = "off" | "ximilar" | "ebay" | "agent" | "ebay_local" | "ebay_agent";
/** A step of a card's pass, in order. */
export type Stage = "identify" | "price" | "grade" | "crop";
/** What a session does with each card: identify it (and grade, price…), or only grade it, tell its condition or crop
 * it. */
export type Task = "identify" | "grade" | "condition" | "crop";
/** The file type cropped pictures are saved as (WebP: Ximilar's file as it is, lossless when cut here). */
export type CropFormat = "jpg" | "png" | "webp";
export type Pairing = "single" | "front_back";
export type SessionStatus = "draft" | "running" | "paused" | "stopped" | "completed" | "failed";
export type ItemStatus = "queued" | "recognizing" | "grading" | "done" | "error";
export type ColorMode = "color" | "gray" | "bw";
export type MultifeedMode = "off" | "default";
export type ScanRotation = "none" | "upside_down";

export interface ScanSettings {
  dpi: number;
  color: ColorMode;
  duplex: boolean;
  pageWidthMm: number;
  pageHeightMm: number;
  multifeed: MultifeedMode;
  rotation: ScanRotation;
  /** Duplex: the scanner's first side of each card is the card's back. */
  backFirst: boolean;
}

export interface SessionOptions {
  task: Task;
  /** Also save each card cropped (a crop-only session always does). */
  saveCrops: boolean;
  /** Where the cropped pictures go; empty = `crops` in the session's own folder. */
  cropFolder: string;
  /** Ximilar evens out the levels and sharpens the crop (only its crops). */
  cropLevel: boolean;
  cropFormat: CropFormat;
  priceStats: boolean;
  slab: boolean;
  grading: GradingMode;
  conditionMode: string;
  pairing: Pairing;
  /** Send each card's back to recognition with its front (sport_id and custom endpoints). */
  bothSides: boolean;
  /** sport_id's generative fallback for cards outside Ximilar's database. */
  magicAi: boolean;
  /** A recognition endpoint path to call instead of the standard one; empty for the standard endpoints. */
  customEndpoint: string;
  /** Send each image as one card over the whole picture, so Ximilar skips detecting it. */
  skipDetection: boolean;
  /** Assert every card's type (from the id mode), side (front; back for the back image) and that it is upright. */
  knownCategory: boolean;
  knownSide: boolean;
  knownRotation: boolean;
  /** Trading cards' writing system for tcg_id ("latin", "japanese", …); empty = detected. */
  alphabet: string;
  /** The game (trading cards) or sport of every card, as Ximilar's taxonomy spells it; empty = detected. */
  subcategory: string;
  scan: ScanSettings;
  syncRemote: boolean;
  /** What identifies the cards (and grades them, unless `gradeEngine` says). */
  engine: Engine;
  /** What grades the cards; null (older sessions) = `engine`, or Ximilar where an agent identifies. */
  gradeEngine?: Engine | null;
  /** Where prices come from; null (older sessions) = Ximilar's when `priceStats`. */
  prices?: Prices | null;
  /** What crops the cards; null (older sessions) = Ximilar. The local model or an agent gives the corners. */
  cropEngine?: Engine | null;
  /** The eBay site its cards are priced on (`EBAY_SITES`); empty = Settings' search site. */
  ebaySite?: string;
  localModel: string;
  /** The service asked by whichever task has `llm` as its engine, and its model; empty = Settings' for the service. */
  llmService?: LlmService;
  llmModel?: string;
  /** The AI agent, LLM service or local model that identifies the cards writes their listing titles too. */
  writeTitles?: boolean;
  /** The title template its cards are listed with; empty = the first that is for each card, `USUAL_TITLE` = none. */
  titleTemplate?: string;
  /** The user's instructions for the AI agent that identifies, prices or crops the cards, after Settings' own. */
  agentInstructions?: string;
  /** Where its cards are kept ("Box 3, Row B"), by the location's id: each card gets it as its own location
   * when it comes in. */
  locationId?: number | null;
  /** The collection its cards go into as they come in ("For sale"), by its id; none = none. */
  collectionId?: number | null;
}

/** Prices, grading or crops added to a finished session's identified cards, and what does it. */
export interface AddToCards {
  /** "ebay" or "agent": Ximilar's prices come only with its identification. */
  prices?: Prices | null;
  grading?: GradingMode | null;
  gradeEngine?: Engine | null;
  conditionMode?: string | null;
  /** The local model that grades or crops; default: the session's. */
  localModel?: string | null;
  /** The LLM service that grades or crops, and its model; default: the session's. */
  llmService?: LlmService | null;
  llmModel?: string | null;
  crops?: boolean;
  cropEngine?: Engine | null;
  /** Where the crops go; default: the session's. */
  cropFolder?: string | null;
  cropFormat?: CropFormat | null;
  cropLevel?: boolean | null;
  /** The eBay site prices come from; default: the session's. */
  ebaySite?: string | null;
}

export interface SessionCounts {
  total: number;
  done: number;
  errors: number;
  queued: number;
  inProgress: number;
  grading: number;
  synced: number;
  /** The cards' prices in US dollars (`values` has every currency). */
  totalPrice: number;
  /** The cards' prices by currency, the largest first. */
  values: Money[];
  ebayDrafts: number;
  /** Published to go live later. */
  ebayScheduled: number;
  ebayListed: number;
  ebaySold: number;
  /** Identified cards nobody has accepted or corrected yet. */
  toReview: number;
  /** Paid Ximilar API calls the cards took. */
  calls: number;
  /** Tokens an LLM service read (questions and pictures) and wrote for the cards. */
  inputTokens?: number;
  outputTokens?: number;
  /** Identified cards in their price stage (searching eBay, or waiting for an AI agent's price). */
  pricing: number;
  /** Cards in their crop stage: being cut here, or waiting for an AI agent's corners. */
  cropping: number;
  /** Cards in their grade stage: being graded here, or waiting for an AI agent's grades. */
  gradeStage: number;
}

export interface Session {
  id: string;
  name: string;
  sourceKind: SourceKind;
  sourceRef: string;
  idMode: IdMode;
  options: SessionOptions;
  status: SessionStatus;
  error: string | null;
  createdAt: string;
  startedAt: string | null;
  finishedAt: string | null;
  remoteSessionId: string | null;
  syncError: string | null;
  /** Why the session's last eBay job stopped. */
  ebayError: string | null;
  ebayCheckedAt: string | null;
  counts: SessionCounts;
}

export interface NewSession {
  name: string;
  sourceKind: SourceKind;
  sourceRef: string;
  idMode: IdMode;
  options: SessionOptions;
}

export interface CardFields {
  name: string;
  fullName: string;
  setName: string;
  setCode: string;
  cardNumber: string;
  series: string;
  year: string;
  subcategory: string;
  /** Who made the card ("Topps"). Like the three below, a detail a listing title can use; typing one doesn't accept the card. */
  brand: string;
  team: string;
  /** The copy's serial number as printed ("43/75"). */
  serial: string;
  /** What a seller says about the card in a title ("RC Auto"): only ever typed. */
  features: string;
}

export interface SlabLabel {
  company: string;
  grade: string;
  certificate: string;
}

/** Where a card's eBay listing is: an unpublished offer, published to go live later, live, sold, or ended
 * without a sale. */
export type EbayStatus = "draft" | "scheduled" | "listed" | "sold" | "ended";

export interface EbayListing {
  /** null: nothing is on eBay yet (the first attempt failed, see `error`). */
  status: EbayStatus | null;
  price: number | null;
  /** The site the offer is on (`EBAY_SITES`), and the price's currency. */
  marketplace: string;
  currency: string;
  listingId: string | null;
  /** The start its offer carries: when a scheduled listing goes live. */
  startsAt: string | null;
  error: string | null;
}

export interface ItemSummary extends CardFields {
  id: number;
  sessionId: string;
  seq: number;
  status: ItemStatus;
  frontPath: string;
  backPath: string | null;
  thumbPath: string | null;
  idType: string | null;
  confidence: string | null;
  distance: number | null;
  price: number | null;
  /** The price's currency (ISO 4217): USD unless it came from another eBay site, or an agent or CSV said so. */
  priceCurrency: string;
  grade: number | null;
  condition: string | null;
  /** What the graded slab's label says, when the card is in one. */
  slab: SlabLabel | null;
  error: string | null;
  synced: boolean;
  /** The user picked the match from the candidates. */
  picked: boolean;
  /** The user typed the card's fields or price. */
  edited: boolean;
  /** The user accepted the match (or corrected it). */
  reviewed: boolean;
  /** An AI agent (over MCP) accepted, picked or corrected it, not the user. */
  agentReviewed: boolean;
  /** What the agent said about the card when it did. */
  reviewNote: string;
  notes: string;
  /** Where the card is kept (a box, a binder page): the name of its location. */
  location: string;
  /** The name of the collection the card is in ("For sale", "Personal"); "" = none. A card is in one at most. */
  collection: string;
  /** The card's location and collection themselves (`CardGroup.id`); none = it has none. */
  locationId?: number | null;
  collectionId?: number | null;
  /** The card's sale, once it sold (on eBay, or wherever the user says): it is out of stock. */
  sold: Sale | null;
  /** The listing title someone wrote for this card; "" = the one its template makes. */
  title: string;
  /** The stage of its pass the card is in or still owes after its first: what an identified card in `grading` waits
   * for. Null while its first stage runs and once its pass ended. */
  stage: Stage | null;
  updatedAt: string;
  /** The card's eBay listing, once one was attempted. */
  ebay: EbayListing | null;
  /** What the user set for its eBay listing apart from the card itself. */
  listingPlan?: ListingPlan;
  /** What its active eBay listings ask, once they were searched. */
  marketRange: PriceRange | null;
}

/** What the user set for a card's eBay listing (`model::ListingPlan`); a part left out isn't set. */
export interface ListingPlan {
  /** The price asked, in `currency`. */
  price?: number | null;
  currency?: string;
  /** The condition an ungraded card is listed in. */
  condition?: CardCondition | "";
  /** A few words on that condition (eBay's condition description). */
  conditionNote?: string;
  /** Buyers may make an offer (Best Offer). */
  bestOffer?: boolean;
  /** Offers of this percent of the price or more are accepted at once, ones under `declinePercent` declined. */
  acceptPercent?: number | null;
  declinePercent?: number | null;
  /** The eBay shipping policy of this listing (an id of `shippingSite`'s); none = the one in Settings. */
  shippingPolicy?: string;
  shippingSite?: string;
  /** The language the card is printed in and where it was made: ISO codes of `lib/ebayLists.ts`; none = not
   * said. Item specifics of trading and sports cards, as the two below. */
  language?: string;
  country?: string;
  /** Whether the card is signed; none = as its features say. */
  autographed?: boolean | null;
  /** eBay's "Vintage"; none = not said. */
  vintage?: boolean | null;
  /** The seller's own label for the listing (eBay's SKU, its "custom label"); none = Cardloader's own. */
  sku?: string;
  /** This listing's own description (plain text with `{parts}`); none = the wording in Settings. */
  description?: string;
}

/** A listing's description as a dialog shows it: as text, and how long it is as eBay is sent it (its markup
 * included) beside the most eBay takes. */
export interface DescriptionPreview {
  text: string;
  length: number;
  limit: number;
}

/** The most a description of the seller's own may be as it is typed (`listing::MAX_DESCRIPTION_TEMPLATE`). */
export const MAX_DESCRIPTION = 3000;
/** The most a label of the seller's own may be (`listing::MAX_SKU`). */
export const MAX_SKU = 50;

/** A yes or no that may be left unsaid (""). */
export type YesNo = "" | "yes" | "no";

/** A change to what one card's eBay listing asks: a part left out stays. A price or percent of 0 and an empty
 * text clear what was set. */
export interface ListingEdit {
  itemId: number;
  price?: number;
  condition?: CardCondition | "";
  conditionNote?: string;
  bestOffer?: boolean;
  acceptPercent?: number;
  declinePercent?: number;
  shippingPolicy?: string;
  /** ISO codes; "" = not said. */
  language?: string;
  country?: string;
  /** "" = as the card's features say. */
  autographed?: YesNo;
  /** "" = not said. */
  vintage?: YesNo;
  /** The seller's own label (SKU), only for a card with no listing on eBay; "" = Cardloader's own. */
  sku?: string;
  /** The listing's own description; "" = the wording in Settings. */
  description?: string;
}

/** What a card's active eBay listings ask, over those that are the card. */
export interface PriceRange {
  min: number;
  max: number;
  average: number;
  median: number;
  count: number;
  currency: string;
}

export interface MarketListing {
  id: string;
  title: string;
  price: number;
  currency: string;
  url: string;
  image: string | null;
  condition: string;
  buying: string[];
  country: string;
  /** It is the card: its price counts in the range. */
  counted: boolean;
}

/** A card's active eBay listings, as last searched. */
export interface EbayMarket {
  query: string;
  /** The eBay site searched (EBAY_DE, …). */
  marketplace: string;
  categoryId: string | null;
  searchedAt: string;
  /** How many listings eBay has for the query. */
  total: number;
  listings: MarketListing[];
  /** Why only some listings count (an AI agent's note). */
  note: string;
  range: PriceRange | null;
}

/** A card's sale: it is no longer in stock. */
export interface Sale {
  /** When it sold (RFC 3339). */
  at: string;
  price: number | null;
  currency: string;
  /** Where it sold: "eBay", "Whatnot", "Card show". */
  via: string;
  /** It was pulled from where it is kept; until then it is on the pick list. */
  picked: boolean;
}

/** What someone says of a sale when marking cards sold. */
export interface SaleInput {
  /** What each card sold for; null = each card's own price, in its currency. */
  price: number | null;
  /** The currency of `price`; "" = US dollars. */
  currency: string;
  via: string;
  /** The day they sold (`2026-12-10`), or a time; null = now. */
  at: string | null;
  /** The cards still have to be pulled from where they are kept: they go on the pick list. */
  toPick: boolean;
}

/** What marking cards sold did. */
export interface SoldItems {
  sold: number;
  /** Of those, cards whose eBay draft or listing is being taken off eBay. */
  ending: number;
  /** Of those, cards that stay on eBay: their listing couldn't be ended from here. */
  stillListed: number;
}

/** Which cards a search asks for by their stock: all, not sold, live on eBay, in stock but not live on eBay, sold,
 * or sold and not pulled from where they are kept yet (the pick list). */
export type Stock = "all" | "in_stock" | "listed" | "unlisted" | "sold" | "to_pick";
/** Where a card is on eBay ("" = anywhere): with a listing that is unpublished, scheduled or live, one of those,
 * ended, with none of the three, or refused by eBay the last time (`db::on_ebay`). */
export type OnEbay = "" | "on_ebay" | "prepared" | "scheduled" | "live" | "ended" | "off_ebay" | "refused";
/** The Cards page's tables: the cards themselves, or each card as its eBay listing. */
export type CardLayout = "cards" | "listings";

/** In a `CardQuery`: the cards in no collection, or kept nowhere. No collection or location has this id. */
export const NO_GROUP = 0;

/** What cards are grouped by: a collection (what they are for) or a location (the box they are kept in). Each has
 * an id that cards, sessions and saved views refer to, so its name and colour change in one place. */
export type GroupKind = "collection" | "location";

/** Which cards the Cards page asks for (`CardQuery` in Rust; every part is plain text or a number there). */
export interface CardQuery {
  /** Text in the name, set, number, location, collection or notes. */
  text: string;
  filter: CardFilter;
  stock: Stock;
  /** Only cards of this collection, by its id; `NO_GROUP` = of none, null = of any. */
  collectionId: number | null;
  /** Only cards kept at this location; `NO_GROUP` = without one, null = anywhere. */
  locationId: number | null;
  ebay: OnEbay;
}

/** A search of the Cards page the user named, to come back to, with the table it was looked at in. */
export interface SavedView extends CardQuery {
  id: string;
  name: string;
  layout: CardLayout;
}

/** A collection or a location with how many identified cards in stock it has. */
export interface CardGroup {
  id: number;
  name: string;
  cards: number;
  /** The badge's colour (`COLLECTION_COLORS` in `Inventory.tsx`); none = the plain one. */
  color?: string;
  /** What its cards in stock are worth, by currency. */
  values?: Money[];
}

/** The collections and locations in use, and how many sold cards wait to be pulled. */
export interface Inventory {
  collections: CardGroup[];
  /** In the order one walks them: "Box 2" before "Box 10". */
  locations: CardGroup[];
  toPick: number;
}

/** A card on the Cards page: an identified card of any session. */
export interface CardRow extends ItemSummary {
  sessionName: string;
  /** Identified cards with the same name, set and number, this one included. */
  copies: number;
}

export type CardFilter = "all" | "review" | "graded" | "duplicates" | "agent";

/** The cards matching a search: the first ones, and the totals of all of them. */
export interface CardSearch {
  cards: CardRow[];
  total: number;
  /** The matches' prices in US dollars (`values` has every currency). */
  value: number;
  /** The matches' prices by currency, the largest first. */
  values: Money[];
}

/** An amount in one currency (ISO 4217): totals of prices in different currencies are kept apart. */
export interface Money {
  currency: string;
  total: number;
}

/** What the user can change on a card by hand. */
export interface ItemEdit extends CardFields {
  price: number | null;
  notes: string;
  location: string;
  /** The card's own listing title; "" = automatic. */
  title: string;
}

/* eslint-disable @typescript-eslint/no-explicit-any */
export type Json = any;

export interface ItemDetail extends ItemSummary {
  eventId: string;
  previewPath: string | null;
  backPreviewPath: string | null;
  recognition: Json | null;
  grading: Json | null;
  gradingImages: string[];
  calls: number;
  inputTokens?: number;
  outputTokens?: number;
  analyzedAt: string | null;
  remoteId: string | null;
  ebaySku: string | null;
  ebayOfferId: string | null;
  /** The card's pictures uploaded to eBay. */
  ebayImages: string[];
  /** Its crop job's result and the cropped pictures saved. */
  crop: Json | null;
  cropImages: string[];
  /** Its active eBay listings, once searched. */
  market: EbayMarket | null;
  /** Why the AI agent that priced the card chose its price. */
  priceNote: string | null;
}

export interface Settings {
  apiBaseUrl: string;
  workspace: string | null;
  defaultFolder: string | null;
  /** The folder sessions last saved cropped pictures to. */
  defaultCropFolder: string | null;
  /** New sessions that identify or grade also save the cards cropped. */
  defaultSaveCrops: boolean;
  /** The file type sessions last saved cropped pictures as. */
  defaultCropFormat: CropFormat;
  defaultScanner: string | null;
  scan: ScanSettings;
  defaultTask: Task;
  defaultIdMode: IdMode;
  defaultGrading: GradingMode;
  defaultPairing: Pairing;
  /** The game (TCG) new sessions start with; empty = any. */
  defaultSubcategory: string;
  /** Condition scale of new sessions: tcgplayer, cardmarket, ebay_tcg, ebay_sport (ximilar: the API only). */
  defaultConditionMode: string;
  /** How cards are brought in, the main one first: what "New session" opens. */
  defaultSources: SourceKind[];
  /** The first-run setup was finished or skipped. */
  setupDone: boolean;
  /** The app's language (i18n/languages.ts); anything unknown reads as English. */
  language: string;
  /** Light or dark (lib/theme.ts): "" = as the computer is, "light", "dark". */
  theme: string;
  priceStats: boolean;
  concurrency: number;
  syncByDefault: boolean;
  engine: Engine;
  localModel: string;
  /** Where local models run: "" = the best GPU there is (else the CPU), "cpu", or a GPU's name ("Vulkan1"). */
  localDevice: string;
  llm: LlmSettings;
  ebay: EbaySettings;
  /** The user's listing title templates, the first that fits a card first; none = the built-in titles. */
  titles: TitleTemplate[];
  /** The CSV export's columns as last chosen, in order; empty = all of them. */
  csvColumns: CsvColumn[];
  /** Headers the user wrote for CSV columns ("name" → "primary name"). */
  csvHeaders: CsvHeaders;
  /** The folder a session's CSV was last exported to. */
  csvFolder: string | null;
  /** Searches of the Cards page the user named. */
  cardViews: SavedView[];
  /** The columns the Cards page's table shows (`lib/cardColumns.ts`); null = the usual ones. */
  cardColumns: string[] | null;
  /** The same for the page's other table, the cards as their eBay listings. */
  listingColumns: string[] | null;
  /** The widths the user dragged a table's columns to, in pixels, by table (`cards`, `listings`, `session`)
   * and column. A column without one is as wide as the table makes it. */
  columnWidths?: Record<string, Record<string, number>>;
  mcp: McpSettings;
  chat: ChatSettings;
}

/** The Chat page: how its assistant treats changes, and what a new conversation starts with. */
export interface ChatSettings {
  /** "ask": every change waits for the user's yes. "run": the "Run & review" tools run without asking;
   * marketplaces, deleting and the defaults still ask. */
  mode: string;
  /** The service the last conversation began with; "" = the one of LLM services. */
  service: string;
  /** Its model, if one was typed; "" = the service's model of Settings. */
  model: string;
}

/** The LLM service new sessions start with, and the model each service is asked for unless a session names another. The
 * API keys are kept apart, like the API token. */
export interface LlmSettings {
  service: LlmService;
  openaiModel: string;
  claudeModel: string;
  openrouterModel: string;
}

/** AI agents driving the app over MCP (on this computer only) and what they may do; reading is always allowed. */
export interface McpSettings {
  enabled: boolean;
  port: number;
  /** Create, run and stop sessions; accept, pick, edit, retry and turn cards; sync; CSV exports. */
  allowRun: boolean;
  /** Delete cards and sessions (also in Cards Cloud). */
  allowDelete: boolean;
  /** eBay drafts and listings, Whatnot and Shopify exports. */
  allowMarket: boolean;
  /** Change the defaults of new sessions. */
  allowSettings: boolean;
  /** Search the web while identifying or pricing cards; off, an agent reads cards from their pictures alone (it is
   * told so with every card). */
  allowWeb: boolean;
  /** The user's own instructions for agents, given with every batch of cards in every session. */
  instructions?: string;
}

/** Claude Desktop on this computer, and whether its configuration starts Cardloader. */
export interface ClaudeDesktop {
  installed: boolean;
  configured: boolean;
  /** Its configuration file. */
  path: string;
}

export interface McpStatus {
  enabled: boolean;
  running: boolean;
  /** The server's address, while it runs. */
  url: string | null;
  /** What agents send as `Authorization: Bearer …`. */
  token: string | null;
  /** This app's program: clients that start a program run it with the argument `mcp`. */
  command: string;
  error: string | null;
  /** When an agent last called a tool. */
  lastUsed: string | null;
}

/** The user's eBay developer keyset (the Cert ID is kept apart, like the API token) and what listings use. */
export interface EbaySettings {
  sandbox: boolean;
  appId: string;
  ruName: string;
  apiBase?: string;
  marketplace: string;
  /** The eBay site card prices are searched on (`EBAY_SITES`), unless a search names another. */
  searchMarketplace: string;
  fulfillmentPolicyId: string;
  paymentPolicyId: string;
  returnPolicyId: string;
  locationKey: string;
  /** The seller's own wording of every listing's description: plain text with `{parts}` of the card and
   * `{details}` for Cardloader's own description. None = Cardloader's description alone. */
  description?: string;
  /** The connected seller; set when connecting. */
  username: string | null;
}

export interface Named {
  id: string;
  name: string;
}

/** What the connected eBay account offers for listings. */
export interface EbaySetup {
  username: string | null;
  /** Business policies are turned on; listings need them. */
  optedIn: boolean;
  fulfillmentPolicies: Named[];
  paymentPolicies: Named[];
  returnPolicies: Named[];
  locations: Named[];
}

/** A column of the CSV export, as `export::CsvColumn` names it; the file's header is the same but `#` for `seq`. */
export type CsvColumn =
  | "seq"
  | "status"
  | "type"
  | "name"
  | "full_name"
  | "set_name"
  | "set_code"
  | "card_number"
  | "series"
  | "year"
  | "category"
  | "confidence"
  | "distance"
  | "picked"
  | "price"
  | "currency"
  | "grade"
  | "condition"
  | "slab_company"
  | "slab_grade"
  | "slab_certificate"
  | "front"
  | "back"
  | "error"
  | "notes"
  | "location"
  | "brand"
  | "team"
  | "serial"
  | "features"
  | "listing_title"
  | "collection"
  | "sold_at"
  | "sold_price"
  | "sold_currency"
  | "sold_via";

/** Headers to write instead of the columns' own, by column (`export::Headers`). */
export type CsvHeaders = Partial<Record<CsvColumn, string>>;

/** What a listing takes in its title. */
export const MAX_TITLE = 80;

/** One part of a listing title. */
export type TitleField =
  | "year"
  | "game"
  | "brand"
  | "set"
  | "setCode"
  | "name"
  | "series"
  | "features"
  | "serial"
  | "printRun"
  | "number"
  | "team"
  | "grade";

/** A session's `titleTemplate` when it uses none of them (`title::USUAL`). */
export const USUAL_TITLE = "usual";

/** The parts of a listing title in the user's order, for the cards it is for. */
export interface TitleTemplate {
  id: string;
  name: string;
  /** The kind of card it is for. */
  kind: "any" | "tcg" | "sport" | "comics";
  /**
   * Which of them: every one, those in a graded slab, those whose features name an autograph, numbered cards and
   * sports cards with a parallel, or none of those.
   */
  only: "any" | "graded" | "autograph" | "parallel" | "regular";
  /** The parts `pattern` names, in order; the app writes them for older versions. */
  fields: TitleField[];
  /** The title with `{part}`s and the user's own words: `{name} {year} Auto {printRun} #{number}`. */
  pattern: string;
}

/** One change for many cards: a text added to (or put in place of) their titles or one of their fields. */
export interface BulkEdit {
  field: "title" | "features" | "brand" | "team" | "series";
  /** `replace` with no text empties the field; a title is then the automatic one again. */
  place: "start" | "end" | "replace";
  text: string;
}

/** A card's listing title, now and after a change. */
export interface TitlePreview {
  /** null: a made-up card, shown while there are no cards yet. */
  itemId: number | null;
  seq: number;
  thumbPath: string | null;
  /** The title as it is. */
  before: string;
  /** The title after the change asked about; without one, the same. */
  title: string;
  /** `title` is the card's own, not a template's. */
  custom: boolean;
  /** What the template makes for the card, whether or not it has its own title. */
  automatic: string;
  /** The template that makes it; "" = the built-in one. */
  template: string;
  /** Parts the card has that didn't fit. */
  leftOut: TitleField[];
  /** The change asked about changes this card. */
  changed: boolean;
  /** Why the card has no listing title, or can't take the change. */
  problem: string | null;
}

/** A card as its eBay listing: a row of the "List on eBay" dialog, and of the Cards page's listings. */
export interface EbayPreview {
  itemId: number;
  seq: number;
  thumbPath: string | null;
  title: string;
  /** The title is the card's own, not a template's. */
  customTitle: boolean;
  /** Parts the card has that didn't fit into the title. */
  leftOut: TitleField[];
  category: string | null;
  condition: string | null;
  /** The item specifics it gets, in the site's language. */
  specifics: { name: string; value: string }[];
  /** The price it is offered at, else the card's own, in `currency`. */
  price: number | null;
  /** The site the listing is on, or would go to: the one its offer was made on, else the selling site. */
  site: string;
  /** That site's currency: the price's. */
  currency: string;
  /** The label (SKU) its listing has on eBay, or would get there: the seller's own for it, else Cardloader's. */
  sku?: string;
  ebay: EbayListing | null;
  /** Its listing on eBay says something else than it would now: publishing or updating it sends the changes. */
  changed?: boolean;
  /** An ungraded card: the condition chosen for it, "" when none was (it is listed as Near Mint). Null: graded. */
  ungraded?: CardCondition | "" | null;
  /** Why it can't be listed. */
  problem: string | null;
}

/** The condition of ungraded cards. */
export type CardCondition = "near_mint" | "excellent" | "very_good" | "poor";

export interface EbayProgress {
  sessionId: string;
  action: "drafts" | "publish" | "update" | "refresh" | "remove" | "";
  done: number;
  total: number;
  running: boolean;
}

/** A marketplace file: TCGplayer's list of ungraded cards, or Whatnot's bulk listing CSV. */
export type ExportFormat = "tcgplayer" | "whatnot" | "shopify";

/** A card left out of an export, and why. */
export interface Skipped {
  seq: number;
  reason: string;
}

export interface TcgplayerExport {
  rows: number;
  skipped: Skipped[];
}

export interface WhatnotOptions {
  /** Auction: the price is the starting bid. */
  listingType: "auction" | "buy_it_now";
  shippingProfile: string;
  offerable: boolean;
  /** For ungraded cards whose condition wasn't graded. */
  condition: CardCondition;
  uploadImages: boolean;
}

export interface WhatnotExport {
  rows: number;
  skipped: Skipped[];
  withoutImages: number;
  /** Why pictures stopped being uploaded. */
  imageError: string | null;
}

export interface ShopifyOptions {
  /** Products: new products with variants; inventory: stock of products imported before. */
  file: "products" | "inventory";
  /** by_card: one product per card, its conditions as variants; per_card: one product per scanned card. */
  grouping: "by_card" | "per_card";
  condition: CardCondition;
  /** Active (published) products instead of drafts. */
  active: boolean;
  uploadImages: boolean;
  /** The store location for the inventory file, exactly as Shopify names it. */
  location: string;
}

export interface ShopifyExport {
  products: number;
  variants: number;
  skipped: Skipped[];
  withoutImages: number;
  imageError: string | null;
}

export interface ExportProgress {
  sessionId: string;
  done: number;
  total: number;
}

/** An on-device model as the Settings page shows it. */
export interface ModelStatus {
  id: string;
  name: string;
  /** "Fast", "Balanced", "Accurate". */
  tier: string;
  /** Parameter count, e.g. "450M". */
  params: string;
  description: string;
  /** Memory the loaded model needs, roughly. */
  memoryMb: number;
  /** Who made it, as the license notice names them. */
  maker: string;
  licenseName: string;
  licenseUrl: string;
  /** The license limits commercial use. */
  commercialLimit: boolean;
  /** A session identified with it can have it write the cards' listing titles. */
  writesTitles: boolean;
  homepage: string;
  /** Bytes, both files. */
  size: number;
  downloaded: number;
  state: "missing" | "downloading" | "ready";
  error: string | null;
  /** This build can run local models. */
  supported: boolean;
}

/** A device llama.cpp can run models on. */
export interface ComputeDevice {
  /** llama.cpp's name ("Vulkan0", "CUDA0", "MTL0", "CPU"): what `settings.localDevice` stores. */
  name: string;
  /** What it is ("NVIDIA GeForce RTX 4070"). */
  description: string;
  kind: "gpu" | "igpu" | "cpu" | "accel" | "unknown";
  /** "Vulkan", "CUDA", "MTL" (Metal), "CPU". */
  backend: string;
  memoryTotal: number;
  memoryFree: number;
}

/** The model in memory and where it ended up. */
export interface ActiveModel {
  model: string;
  runsOn: string;
  /** Layers on the GPU, of `layers`: fewer when the GPU's free memory couldn't hold them all. */
  gpuLayers: number;
  layers: number;
  /** Why it runs on the CPU though a GPU was wanted. */
  fallback: string | null;
}

export interface DeviceList {
  supported: boolean;
  devices: ComputeDevice[];
  active: ActiveModel | null;
}

export interface CompareRow {
  itemId: number;
  seq: number;
  ximilar: string;
  local: string;
  nameMatches: boolean;
  numberMatches: boolean;
  seconds: number;
  error: string | null;
}

/** How often the local model agrees with what Ximilar identified. */
export interface CompareReport {
  model: string;
  cards: number;
  names: number;
  numbers: number;
  withNumber: number;
  secondsPerCard: number;
  cancelled: boolean;
  rows: CompareRow[];
}

/** Cards analysed on one local day (`YYYY-MM-DD`). */
export interface DayCount {
  date: string;
  cards: number;
  /** Paid Ximilar API calls of the cards analysed that day. */
  calls: number;
}

export interface SettingsView extends Settings {
  tokenSet: boolean;
  /** "dev": a development build on macOS, which keeps the token in the settings file. */
  tokenStorage: "keychain" | "file" | "dev" | null;
  ebayCertSet: boolean;
  ebayConnected: boolean;
  /** The ImgBB key that hosts pictures for the Whatnot export. */
  imgbbKeySet: boolean;
  /** The LLM services with an API key saved. */
  llmKeys: LlmService[];
  /** eBay listings can be searched (a keyset, or EBAY_APP_ID). */
  ebaySearch: boolean;
}

export interface AppInfo {
  version: string;
  /** Where sessions, thumbnails and the database are kept. */
  dataDir: string;
  dataBytes: number;
}

/** What "Delete all data" took away. */
export interface DeletedData {
  sessions: number;
  cards: number;
  /** Conversations of the Chat page. */
  chats: number;
}

/** A conversation of the Chat page with the assistant, which keeps the service and model it began with. */
export interface Chat {
  id: string;
  /** How it began: the first line of the first message. */
  title: string;
  service: LlmService;
  model: string;
  createdAt: string;
  updatedAt: string;
  inputTokens: number;
  outputTokens: number;
  /** The user's messages in it. */
  questions: number;
  /** The assistant is answering. */
  running: boolean;
  /** The id of the call that waits for the user's yes or no. */
  asks: string | null;
}

/** What decides whether the user is asked before a tool runs: "read" never, "run" by the mode, the others always. */
export type ChatGroup = "read" | "run" | "delete" | "market" | "settings";

/** A tool the assistant asked for. */
export interface ChatCall {
  id: string;
  name: string;
  /** The tool's name for people (English, as agents see it); empty for a tool there isn't. */
  title: string;
  group: ChatGroup | "";
  arguments: unknown;
}

/** What a tool answered, the text cut to what a page can show. */
export interface ChatResult {
  id: string;
  text: string;
  /** "failed": the tool's error. "declined": the user said no. "stopped": the answer was stopped before it ran. */
  state: "done" | "failed" | "declined" | "stopped";
  /** How many pictures came with it. */
  pictures: number;
}

export type ChatMessage =
  | { kind: "user"; id: number; text: string; at: string }
  /** A reply: what the model wrote and the tools it asked for. */
  | { kind: "model"; id: number; text: string; calls: ChatCall[] }
  /** What the tools of the reply before answered, as far as they have. */
  | { kind: "results"; id: number; results: ChatResult[] }
  /** The app's own word: "stopped", "steps" (too many), "empty" (the model said nothing), "error" with why. */
  | { kind: "note"; id: number; code: string; text: string };

export interface ChatView extends Chat {
  messages: ChatMessage[];
}

/** A backup file: everything Cardloader keeps (`backup.rs`). */
export interface BackupInfo {
  path: string;
  createdAt: string;
  appVersion: string;
  sessions: number;
  cards: number;
  /** The app's own files in it (thumbnails, previews, scans, grading pictures, crops). */
  files: number;
  /** The user's own pictures in it. */
  originals: number;
  bytes: number;
}

/** How far writing or reading a backup is, in files. */
export interface BackupProgress {
  done: number;
  total: number;
}

/** A newer release of the app. */
export interface UpdateInfo {
  version: string;
  currentVersion: string;
}

export interface UpdateProgress {
  downloaded: number;
  total: number | null;
}

export interface ConnectionCheck {
  ok: boolean;
  account: string | null;
  error: string | null;
  cardsCloud: boolean;
  cardsCloudError: string | null;
}

export interface DeviceInfo {
  id: string;
  name: string;
  backend: string;
}

export interface ScannerSupport {
  backend: "sane" | "twain";
  available: boolean;
  hint: string | null;
}

export interface Page<T> {
  count: number;
  next: string | null;
  previous: string | null;
  results: T[];
}

/** A session in Cards Cloud as the API returns it (snake_case). */
export interface RemoteSession {
  id: string;
  name: string;
  description: string;
  game: string;
  platform: string;
  status: "live" | "closed";
  started: string;
  ended: string | null;
  identification_count: number;
  total_price: number;
  client: Json;
  meta_data: Json;
}

/** A Cards Cloud row (snake_case). */
export interface RemoteItem {
  id: string;
  event_id: string;
  seen: string;
  id_type: string;
  name: string;
  full_name: string;
  set_name: string;
  set_code: string;
  card_number: string;
  series: string;
  year: string;
  subcategory: string;
  distance: number | null;
  confidence: string | null;
  links: Record<string, string>;
  alternatives: Json[];
  price_stats: Json[];
  price: number | null;
  image: string | null;
  thumbnail: string | null;
  grading?: Json;
  grade?: number | null;
  sold: boolean;
  note: string;
}

export const api = {
  getSettings: () => invoke<SettingsView>("get_settings"),
  saveSettings: (settings: Settings) => invoke<SettingsView>("save_settings", { settings }),
  setToken: (token: string) => invoke<SettingsView>("set_token", { token }),
  testConnection: () => invoke<ConnectionCheck>("test_connection"),
  /** An LLM service's API key; "" removes it. */
  setLlmKey: (service: LlmService, key: string) => invoke<SettingsView>("set_llm_key", { service, key }),
  /** The service's models that can read cards; fails when it refuses the saved key. */
  llmModels: (service: LlmService) => invoke<LlmModel[]>("llm_models", { service }),
  mcpStatus: () => invoke<McpStatus>("mcp_status"),
  claudeDesktopStatus: () => invoke<ClaudeDesktop>("claude_desktop_status"),
  /** Adds Cardloader to Claude Desktop's MCP servers (Claude starts it when it opens again). */
  addToClaudeDesktop: () => invoke<ClaudeDesktop>("add_to_claude_desktop"),
  /** A new token for agents; the old one stops working. */
  regenerateMcpToken: () => invoke<McpStatus>("regenerate_mcp_token"),

  listSessions: () => invoke<Session[]>("list_sessions"),
  dashboardActivity: (days: number) => invoke<DayCount[]>("dashboard_activity", { days }),
  getSession: (id: string) => invoke<Session>("get_session", { id }),
  /** `remoteSession`: the ID or link of a Cards Cloud session to continue; files whose cards it has are skipped. */
  createSession: (session: NewSession, remoteSession?: string) =>
    invoke<Session>("create_session", { session, remoteSession: remoteSession || null }),
  /** Settings apply to the cards analysed from then on; not while the session runs. */
  updateSession: (id: string, name: string, idMode: IdMode, options: SessionOptions) =>
    invoke<Session>("update_session", { id, name, idMode, options }),
  renameSession: (id: string, name: string) => invoke<Session>("rename_session", { id, name }),
  deleteSession: (id: string, deleteRemote = false) => invoke<void>("delete_session", { id, deleteRemote }),
  /** The session's image folder (the scans, for scanner sessions). */
  sessionFolder: (id: string) => invoke<string>("session_folder", { id }),
  /** A crop session's folder of cropped pictures (made if missing). */
  cropsFolder: (id: string) => invoke<string>("crops_folder", { id }),
  /** Searches eBay for the card's active listings and keeps them on it. */
  findEbayListings: (itemId: number, query?: string, marketplace?: string) =>
    invoke<ItemDetail>("find_ebay_listings", { itemId, query: query ?? null, marketplace: marketplace ?? null }),
  /** Only these listings of the card's last eBay search are the card: its price range counts them alone. */
  keepEbayListings: (itemId: number, listingIds: string[]) =>
    invoke<ItemDetail>("keep_ebay_listings", { itemId, listingIds }),
  /** `columns` in their order, headed as `headers` renames them; all is remembered for the next export. */
  exportCsv: (id: string, path: string, columns: CsvColumn[], headers: CsvHeaders) =>
    invoke<number>("export_csv", { id, path, columns, headers }),
  previewCsv: (path: string) => invoke<CsvPreview>("preview_csv", { path }),
  /** A new session from a CSV; with `reanalyze`, identified rows with an image are analysed again. */
  importCsv: (session: NewSession, reanalyze: boolean) => invoke<Session>("import_csv", { session, reanalyze }),
  /** `source: false` analyses only the queued cards (cards to analyse again): no new scan, no new files. */
  runSession: (id: string, source = true) => invoke<void>("run_session", { id, source }),
  pauseSession: (id: string) => invoke<void>("pause_session", { id }),
  stopSession: (id: string) => invoke<void>("stop_session", { id }),
  retryItems: (id: string, itemIds?: number[]) => invoke<number>("retry_items", { id, itemIds }),
  /** Adds prices or grading to the session's identified cards (`itemIds`, else all) and runs them: how many. */
  addToCards: (id: string, itemIds: number[] | null, add: AddToCards) =>
    invoke<number>("add_to_cards", { id, itemIds, add }),
  syncSession: (id: string) => invoke<void>("sync_session", { id }),
  listItems: (sessionId: string) => invoke<ItemSummary[]>("list_items", { sessionId }),
  getItem: (id: number) => invoke<ItemDetail>("get_item", { id }),
  /** Makes candidate `index` (into the response's alternatives) the card's match. */
  selectMatch: (id: number, index: number) => invoke<ItemDetail>("select_match", { id, index }),
  /** Identified cards of every session, newest first: `limit` of those the query asks for, after the first
   * `offset`, with the totals of all of them. */
  searchCards: (query: CardQuery, limit?: number, offset?: number) =>
    invoke<CardSearch>("search_cards", { query, limit, offset }),
  /** The collections and locations in use, and how many sold cards wait to be pulled. */
  /** Writes everything into one file; with `originals`, the user's own pictures too. Progress: onBackupProgress. */
  exportBackup: (path: string, originals: boolean) => invoke<BackupInfo>("export_backup", { path, originals }),
  /** What a backup file holds; refuses a file that isn't one, or one of a newer version. */
  inspectBackup: (path: string) => invoke<BackupInfo>("inspect_backup", { path }),
  /** Reads a backup; it replaces everything here when the app starts next (`restartApp`). */
  importBackup: (path: string) => invoke<BackupInfo>("import_backup", { path }),
  restartApp: () => invoke<void>("restart_app"),
  /** Deletes every session and card, and with `groups` the collections and boxes; settings and keys stay. Cards
   *  with a listing on eBay are refused unless `leaveListings` says the listings stay there. */
  deleteAllData: (groups: boolean, leaveListings: boolean) =>
    invoke<DeletedData>("delete_all_data", { groups, leaveListings }),
  /** The Chat page's conversations, the one last written in first. */
  listChats: () => invoke<Chat[]>("list_chats"),
  getChat: (id: string) => invoke<ChatView>("get_chat", { id }),
  /** The user's message: in a conversation, or with `id` null as the start of a new one with a service's model
   * (none = the ones of Settings). The answer comes through `onChatUpdated`. */
  sendChat: (id: string | null, text: string, service?: LlmService, model?: string) =>
    invoke<ChatView>("send_chat", { id, text, service, model }),
  /** The user's yes or no to the tool that waits for it. */
  answerChat: (id: string, call: string, allow: boolean) => invoke<void>("answer_chat", { id, call, allow }),
  stopChat: (id: string) => invoke<void>("stop_chat", { id }),
  deleteChat: (id: string) => invoke<void>("delete_chat", { id }),
  /** "ask" or "run" (`ChatSettings.mode`); resolves what is kept. */
  setChatMode: (mode: string) => invoke<string>("set_chat_mode", { mode }),
  getInventory: () => invoke<Inventory>("get_inventory"),
  /** Puts the cards into a collection, or where they are kept; null takes them out of theirs. */
  groupItems: (kind: GroupKind, itemIds: number[], group: number | null) =>
    invoke<number>("group_items", { kind, itemIds, group }),
  /** The collection or location (box) of that name, made if there is none yet (whatever its case); a colour given
   * (`COLLECTION_COLORS`) becomes its badge's. */
  createGroup: (kind: GroupKind, name: string, color = "") => invoke<CardGroup>("create_group", { kind, name, color }),
  /** A collection's or a location's name and colour ("" = the plain one). The name of another one joins the two;
   * the answer is the id it has now. */
  editGroup: (kind: GroupKind, id: number, name: string, color: string) =>
    invoke<number>("edit_group", { kind, id, name, color }),
  /** Deletes a collection or a location; its cards stay, in none. */
  deleteGroup: (kind: GroupKind, id: number) => invoke<number>("delete_group", { kind, id }),
  /** Keeps the columns the Cards page's table shows (null = the usual ones) and answers them. */
  /** Keeps the columns of the Cards page's table: the cards' own, or with `listings` the one of their eBay
   * listings. */
  saveCardColumns: (columns: string[] | null, listings = false) =>
    invoke<string[] | null>("save_card_columns", { columns, listings }),
  /** Keeps the widths the user dragged a table's columns to (none = every column as the table makes it). */
  saveColumnWidths: (table: string, widths: Record<string, number>) =>
    invoke<Record<string, number>>("save_column_widths", { table, widths }),
  /** Marks the cards sold; one that is a draft or live on eBay is taken off eBay. */
  sellItems: (itemIds: number[], sale: SaleInput) => invoke<SoldItems>("sell_items", { itemIds, sale }),
  /** Takes the cards' sales back: they are in stock again. */
  restockItems: (itemIds: number[]) => invoke<number>("restock_items", { itemIds }),
  /** Sold cards were pulled from where they are kept, or with `picked: false` weren't yet. */
  pickItems: (itemIds: number[], picked = true) => invoke<number>("pick_items", { itemIds, picked }),
  /** Keeps the Cards page's saved views as given (one without an id gets one) and returns them. */
  saveCardViews: (views: SavedView[]) => invoke<SavedView[]>("save_card_views", { views }),
  /** Opens the system's print dialog for the page shown. */
  printPage: () => invoke<void>("print_page"),
  /** Saves what the user typed: the card fields and price (once identified), notes and location. */
  updateItem: (id: number, edit: ItemEdit) => invoke<ItemDetail>("update_item", { id, edit }),
  /**
   * The listing titles of the cards named (else of the newest cards, else of made-up ones): as they are, with
   * templates not saved yet, or as a change to many cards would make them.
   */
  previewTitles: (query: { itemIds?: number[]; edit?: BulkEdit; templates?: TitleTemplate[] }) =>
    invoke<TitlePreview[]>("preview_titles", { query }),
  /** Adds a text to the listing titles or a field of many cards; cards that can't take it are skipped. */
  editItems: (itemIds: number[], edit: BulkEdit) =>
    invoke<{ changed: number; skipped: number }>("edit_items", { itemIds, edit }),
  /** Turns a card's image upright when Ximilar found it upside down (cardloader's copies only). */
  turnItem: (id: number) => invoke<ItemDetail>("turn_item", { id }),
  /** Turns upright those of the cards Ximilar found upside down; the others are counted as skipped. */
  turnItems: (itemIds: number[]) => invoke<{ turned: number; skipped: number }>("turn_items", { itemIds }),
  /** Accepts the cards' matches, or with `reviewed: false` takes that back. */
  reviewItems: (sessionId: string, itemIds: number[], reviewed = true) =>
    invoke<number>("review_items", { sessionId, itemIds, reviewed }),
  /** Deletes cards from a stopped session; running the folder again doesn't bring them back. */
  deleteItems: (sessionId: string, itemIds: number[]) => invoke<number>("delete_items", { sessionId, itemIds }),
  countImages: (path: string) => invoke<number>("count_images", { path }),
  appInfo: () => invoke<AppInfo>("app_info"),
  /** A newer release, or null. */
  checkUpdate: () => invoke<UpdateInfo | null>("check_update"),
  /** Installs the update the last check found and restarts the app; progress arrives through onUpdateProgress. */
  installUpdate: () => invoke<void>("install_update"),

  listModels: () => invoke<ModelStatus[]>("list_models"),
  /** Starts or resumes a download; progress arrives through onModelUpdated. */
  downloadModel: (id: string) => invoke<ModelStatus>("download_model", { id }),
  cancelModelDownload: (id: string) => invoke<void>("cancel_model_download", { id }),
  /** The CPU and GPUs local models can run on, and where the loaded model runs. */
  localDevices: () => invoke<DeviceList>("local_devices"),
  deleteModel: (id: string) => invoke<ModelStatus>("delete_model", { id }),
  /** `runId` (chosen by the caller) names the comparison for its progress events and for cancelling it. */
  compareLocal: (sessionId: string, runId: string, model?: string) =>
    invoke<CompareReport>("compare_local", { sessionId, runId, model }),
  cancelCompare: (runId: string) => invoke<void>("cancel_compare", { runId }),

  scannerSupport: () => invoke<ScannerSupport>("scanner_support"),
  listScanners: () => invoke<DeviceInfo[]>("list_scanners"),
  /** Opens the TWAIN driver's settings dialog; true when its settings were saved for later scans. */
  scannerDriverSettings: (device: string) => invoke<boolean>("scanner_driver_settings", { device }),

  listRemoteSessions: (page: number, search = "") =>
    invoke<Page<RemoteSession>>("list_remote_sessions", { page, search }),
  renameRemoteSession: (id: string, name: string) => invoke<RemoteSession>("rename_remote_session", { id, name }),
  deleteRemoteSession: (id: string) => invoke<void>("delete_remote_session", { id }),
  getRemoteSession: (id: string) => invoke<{ session: RemoteSession; summary: Json }>("get_remote_session", { id }),
  listRemoteItems: (sessionId: string, page: number) =>
    invoke<Page<RemoteItem>>("list_remote_items", { sessionId, page }),

  setEbayCert: (certId: string) => invoke<SettingsView>("set_ebay_cert", { certId }),
  /** Opens eBay's consent page in a window and keeps the login. */
  ebayConnect: () => invoke<SettingsView>("ebay_connect"),
  /** Connects with the address (or code) eBay showed after consent. */
  ebayConnectWith: (text: string) => invoke<SettingsView>("ebay_connect_with", { text }),
  ebayDisconnect: () => invoke<SettingsView>("ebay_disconnect"),
  /** The seller's policies on `marketplace` (the site chosen in Settings, saved or not) and locations. */
  ebaySetup: (marketplace?: string) => invoke<EbaySetup>("ebay_setup", { marketplace: marketplace ?? null }),
  ebayOptIn: (marketplace?: string) => invoke<EbaySetup>("ebay_opt_in", { marketplace: marketplace ?? null }),
  ebayCreateLocation: (postalCode: string, country: string, marketplace?: string) =>
    invoke<EbaySetup>("ebay_create_location", { postalCode, country, marketplace: marketplace ?? null }),
  ebayPreview: (sessionId: string) => invoke<EbayPreview[]>("ebay_preview", { sessionId }),
  /** The same for cards of any sessions, in the order asked. */
  ebayPreviewCards: (itemIds: number[]) => invoke<EbayPreview[]>("ebay_preview_cards", { itemIds }),
  /** Unpublished offers (drafts) at these prices; progress arrives through onEbayProgress. Without a session
   * (null) the cards may be of several: each session's are its own job, and none starts unless all can. */
  ebayCreateDrafts: (
    sessionId: string | null,
    items: { itemId: number; price: number }[],
    /** For ungraded cards; null = the one chosen for each card. */
    condition: CardCondition | null,
  ) => invoke<void>("ebay_create_drafts", { sessionId, items, condition }),
  /** Keeps what the user set for cards' eBay listings; nothing goes to eBay. Returns how many changed. */
  planListings: (edits: ListingEdit[]) => invoke<number>("plan_listings", { edits }),
  /** Sends eBay the cards' listings as they read now, onto the listings they have there. */
  ebayUpdate: (sessionId: string | null, itemIds: number[]) => invoke<void>("ebay_update", { sessionId, itemIds }),
  /** Publishes unpublished listings: live now, or at `start` (a time with its offset). With a start, the cards
   * named that are scheduled already are moved to it. A session's (all of them, or the cards named), or
   * without a session the cards named, of any sessions. */
  ebayPublish: (sessionId: string | null, itemIds?: number[], start?: string) =>
    invoke<void>("ebay_publish", { sessionId, itemIds, start }),
  ebayRefresh: (sessionId: string, force = false) => invoke<void>("ebay_refresh", { sessionId, force }),
  /** Deletes drafts and ends live listings: a session's cards, or without one cards of any sessions. */
  ebayRemove: (sessionId: string | null, itemIds: number[]) => invoke<void>("ebay_remove", { sessionId, itemIds }),
  ebayCancel: (sessionId: string) => invoke<void>("ebay_cancel", { sessionId }),
  ebayJob: (sessionId: string) => invoke<EbayProgress | null>("ebay_job", { sessionId }),
  /** Every session's running eBay job. */
  ebayJobs: () => invoke<EbayProgress[]>("ebay_jobs"),
  /** A listing's address on the eBay site it is on (`marketplace`; none = ebay.com). */
  ebayListingUrl: (listingId: string, marketplace?: string | null) =>
    invoke<string>("ebay_listing_url", { listingId, marketplace: marketplace || null }),
  /**
   * How a listing's description reads: the card's, or without one the newest card's. `wording`: the wording
   * for every listing, when it isn't saved yet; `own`: the listing's own, when it isn't saved yet ("" = none,
   * so the wording for every listing shows).
   */
  previewDescription: (query: { itemId?: number; wording?: string; own?: string }) =>
    invoke<DescriptionPreview>("preview_description", {
      itemId: query.itemId ?? null,
      wording: query.wording ?? null,
      own: query.own ?? null,
    }),

  setImgbbKey: (key: string) => invoke<SettingsView>("set_imgbb_key", { key }),
  /** The session's identified cards as the marketplace would get them. */
  exportPreview: (sessionId: string, format: ExportFormat) =>
    invoke<EbayPreview[]>("export_preview", { sessionId, format }),
  exportTcgplayer: (
    sessionId: string,
    items: { itemId: number; price: number }[],
    condition: CardCondition,
    path: string,
  ) => invoke<TcgplayerExport>("export_tcgplayer", { sessionId, items, condition, path }),
  /** Uploads the pictures (progress through onExportProgress), then writes the file. */
  exportWhatnot: (
    sessionId: string,
    items: { itemId: number; price: number }[],
    options: WhatnotOptions,
    path: string,
  ) => invoke<WhatnotExport>("export_whatnot", { sessionId, items, options, path }),
  /** Product CSV (pictures uploaded first; progress through onExportProgress) or inventory CSV. */
  exportShopify: (
    sessionId: string,
    items: { itemId: number; price: number }[],
    options: ShopifyOptions,
    path: string,
  ) => invoke<ShopifyExport>("export_shopify", { sessionId, items, options, path }),
  cancelExport: (sessionId: string) => invoke<void>("cancel_export", { sessionId }),
};

export function onSessionUpdated(cb: (s: Session) => void): Promise<UnlistenFn> {
  return listen<Session>("session-updated", (e) => cb(e.payload));
}

/** A session was deleted (by an agent, or elsewhere in the app). */
export function onSessionDeleted(cb: (id: string) => void): Promise<UnlistenFn> {
  return listen<string>("session-deleted", (e) => cb(e.payload));
}

export function onModelUpdated(cb: (m: ModelStatus) => void): Promise<UnlistenFn> {
  return listen<ModelStatus>("model-updated", (e) => cb(e.payload));
}

export interface CompareProgress {
  runId: string;
  done: number;
  total: number;
  row: CompareRow;
}

export function onCompareProgress(cb: (p: CompareProgress) => void): Promise<UnlistenFn> {
  return listen<CompareProgress>("compare-progress", (e) => cb(e.payload));
}

export function onEbayProgress(cb: (p: EbayProgress) => void): Promise<UnlistenFn> {
  return listen<EbayProgress>("ebay-progress", (e) => cb(e.payload));
}

export function onExportProgress(cb: (p: ExportProgress) => void): Promise<UnlistenFn> {
  return listen<ExportProgress>("export-progress", (e) => cb(e.payload));
}

export function onBackupProgress(cb: (p: BackupProgress) => void): Promise<UnlistenFn> {
  return listen<BackupProgress>("backup-progress", (e) => cb(e.payload));
}

export function onUpdateProgress(cb: (p: UpdateProgress) => void): Promise<UnlistenFn> {
  return listen<UpdateProgress>("update-progress", (e) => cb(e.payload));
}

/** A conversation went on: a reply, a tool's result, a question to the user, the end of an answer. */
export function onChatUpdated(cb: (c: Chat) => void): Promise<UnlistenFn> {
  return listen<Chat>("chat-updated", (e) => cb(e.payload));
}

export function onItemUpdated(cb: (i: ItemSummary) => void): Promise<UnlistenFn> {
  return listen<ItemSummary>("item-updated", (e) => cb(e.payload));
}

/** Errors from commands arrive as strings. */
export function errorText(e: unknown): string {
  if (typeof e === "string") return e;
  if (e instanceof Error) return e.message;
  return JSON.stringify(e);
}
