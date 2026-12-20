// One shape for the table and detail panel, built from a local item or a Cards Cloud row.

import type {
  CardFields,
  EbayMarket,
  PriceRange,
  EbayListing,
  EbayPreview,
  ItemDetail,
  ItemEdit,
  ItemStatus,
  ItemSummary,
  Json,
  ListingPlan,
  LlmService,
  RemoteItem,
  Sale,
  SlabLabel,
  Stage,
} from "./api";
import { t } from "../i18n";
import { basename, fileUrl, LLM_NAMES } from "./format";

export interface Row {
  key: string;
  seq: number;
  thumb?: string;
  /** The card's own name; the set and number have their own column. */
  name: string;
  fullName: string;
  setName: string;
  cardNumber: string;
  idType: string | null;
  confidence: string | null;
  price: number | null;
  /** The price's currency (ISO 4217). */
  priceCurrency: string;
  grade: number | null;
  condition: string | null;
  slab?: SlabLabel | null;
  status?: ItemStatus;
  /** The stage a local card's pass is in or still owes after its first (`ItemSummary.stage`). */
  stage?: Stage | null;
  error?: string | null;
  synced?: boolean;
  picked?: boolean;
  edited?: boolean;
  /** Identified, and nobody has accepted or corrected it yet. */
  toReview?: boolean;
  /** The user accepted the match as it was (picked and edited cards show that instead). */
  accepted?: boolean;
  /** Accepted, picked or edited. */
  reviewed?: boolean;
  /** An AI agent accepted, picked or edited it (not the user), and what it said. */
  byAgent?: boolean;
  reviewNote?: string;
  location?: string;
  collection?: string;
  /** The location and the collection themselves (`CardGroup.id`), whose colours a row looks up. */
  locationId?: number | null;
  collectionId?: number | null;
  /** The card's sale, once it sold. */
  sold?: Sale | null;
  /** Cards page: the session it is in, and how many identified cards are the same card. */
  sessionName?: string;
  copies?: number;
  ebay?: EbayListing | null;
  /** What its active eBay listings ask. */
  marketRange?: PriceRange | null;
  /** The card as its eBay listing, once that was read (the listing columns show it). */
  listing?: EbayPreview;
  year?: string;
  /** What the user set for its eBay listing. */
  plan?: ListingPlan;
}

export interface CardImage {
  label: string;
  src?: string;
  /** Local file to open in the system viewer. */
  path?: string;
}

export interface CardView {
  title: string;
  /** The user picked the match. */
  picked?: boolean;
  /** The user typed the card's fields or price. */
  edited?: boolean;
  toReview?: boolean;
  accepted?: boolean;
  /** An AI agent accepted, picked or edited it (not the user), and what it said. */
  byAgent?: boolean;
  reviewNote?: string;
  /** What the edit form starts from (local cards only). */
  edit?: ItemEdit;
  status?: ItemStatus;
  /** The stage a local card's pass is in or still owes after its first (`ItemSummary.stage`). */
  stage?: Stage | null;
  error?: string | null;
  fields: [string, string][];
  idType: string | null;
  confidence: string | null;
  distance: number | null;
  price: number | null;
  /** The price's currency (ISO 4217). */
  priceCurrency: string;
  priceStats: Json[];
  links: Record<string, string>;
  alternatives: Candidate[];
  slab: Json | null;
  grade: number | null;
  condition: string | null;
  gradingEndpoint: string | null;
  gradingRecords: Json[];
  /** What the AI agent or the LLM service (`gradingBy`, its name) that graded the card said decided it. */
  gradingNote?: string;
  gradingBy?: string;
  images: CardImage[];
  gradingImages: CardImage[];
  /** The card cropped and straightened (front, then back). */
  cropImages: CardImage[];
  raw: Json;
  /** Read by an on-device model: which one, and how long it took. */
  local?: { model: string; seconds: number | null };
  /** Its active eBay listings, once searched (local cards only). */
  market?: EbayMarket | null;
  /** Why the AI agent that priced the card chose its price. */
  priceNote?: string | null;
  /** Identified by an AI agent: how sure it was, and what it read. */
  agent?: { certainty: string | null; note: string };
  /** Identified by an LLM service: which one and with what model, how sure it was, and what it read. */
  llm?: { service: string; model: string; certainty: string | null; note: string };
  /** What an LLM service processed for the card, whatever it did. */
  tokens?: { input: number; output: number };
  /** How Ximilar read it, when not the usual way: "front + back", "Magic AI", a custom endpoint. */
  via?: string;
  /** Ximilar found the card turned in the image (its `Rotation` tag wasn't `rotation_ok`). */
  rotation?: Rotation | null;
}

export interface Rotation {
  /** "Upside down", "Turned left". */
  label: string;
  /** The tag as Ximilar names it, e.g. `rotated_upside_down`. */
  tag: string;
  prob: number | null;
}

/** Another possible match, after the best one. */
export interface Candidate {
  /** Index into the response's `alternatives`. */
  index: number;
  name: string;
  /** "Set (CODE) · #12 · 2000" */
  detail: string;
  fullName: string;
  distance: number | null;
  confidence: string | null;
  price: number | null;
}

/** Same tiers as the Rust side (`recognition::tier`). */
export function tier(distance: number | null | undefined): string | null {
  if (distance == null || !Number.isFinite(distance)) return null;
  return distance <= 0.3 ? "high" : distance <= 0.4 ? "medium" : "low";
}

/** The ungraded median, else the graded one, else overall (same rule as the Rust side). */
export function representativePrice(stats: Json[] | null | undefined): number | null {
  for (const kind of ["ungraded", "graded", "overall"]) {
    for (const e of stats ?? []) {
      if (e?.stats_type !== kind) continue;
      const median = (e.value ?? e)?.median;
      if (typeof median === "number" && Number.isFinite(median) && median >= 0) return median;
    }
  }
  return null;
}

const str = (v: unknown): string => (v == null ? "" : String(v).trim());

/** `distances[0]` belongs to the best match, so alternative `i` has `distances[i + 1]`. */
export function candidates(alternatives: Json[] | null | undefined, distances?: Json[] | null): Candidate[] {
  const list: Candidate[] = [];
  (alternatives ?? []).forEach((a: Json, i: number) => {
    if (!a || typeof a !== "object") return;
    const set = str(a.set ?? a.set_name ?? a.publisher);
    const code = str(a.set_code);
    const number = str(a.card_number ?? a.card_no ?? a.number);
    const parts = [code && set ? `${set} (${code})` : set || code, number && `#${number}`, str(a.year ?? a.date)];
    const fullName = str(a.full_name);
    const raw = a.distance ?? distances?.[i + 1];
    const distance = typeof raw === "number" ? raw : null;
    list.push({
      index: i,
      name: str(a.name ?? a.title) || fullName || t("common.unknown"),
      detail: parts.filter(Boolean).join(" · "),
      fullName,
      distance,
      confidence: tier(distance),
      price: representativePrice(a.price_stats),
    });
  });
  return list;
}

/** Same rule as the Rust side (`db::TO_REVIEW`): identified, and not accepted or corrected yet. */
/** Grade-only and crop-only sessions' cards have no type: there is no match to review. */
export function needsReview(i: Pick<ItemSummary, "status" | "reviewed" | "idType">): boolean {
  return (i.status === "done" || i.status === "grading") && !i.reviewed && i.idType != null;
}

/** Accepted as Ximilar matched it: reviewed, without a pick or an edit. */
export function isAccepted(i: Pick<ItemSummary, "reviewed" | "picked" | "edited">): boolean {
  return i.reviewed && !i.picked && !i.edited;
}

/** Reviewed by an AI agent over MCP: the user hasn't looked at it themselves. */
export function byAgent(i: Pick<ItemSummary, "reviewed" | "agentReviewed">): boolean {
  return i.reviewed && i.agentReviewed;
}

const CARD_FIELDS: (keyof CardFields)[] = [
  "name",
  "fullName",
  "setName",
  "setCode",
  "cardNumber",
  "series",
  "year",
  "subcategory",
  "brand",
  "team",
  "serial",
  "features",
];

export function editOf(i: ItemSummary): ItemEdit {
  const card = Object.fromEntries(CARD_FIELDS.map((k) => [k, i[k] ?? ""])) as unknown as CardFields;
  return { ...card, price: i.price, notes: i.notes ?? "", location: i.location ?? "", title: i.title ?? "" };
}

export function rowFromItem(i: ItemSummary): Row {
  return {
    key: String(i.id),
    seq: i.seq,
    thumb: fileUrl(i.thumbPath),
    // A card graded or cropped without identifying it goes by its file.
    name: i.name || i.fullName || (i.idType == null && i.status !== "queued" ? basename(i.frontPath) : ""),
    fullName: i.fullName || i.name || i.frontPath,
    setName: i.setName,
    cardNumber: i.cardNumber,
    idType: i.idType,
    confidence: i.confidence,
    price: i.price,
    priceCurrency: i.priceCurrency,
    grade: i.grade,
    condition: i.condition,
    slab: i.slab,
    status: i.status,
    stage: i.stage,
    error: i.error,
    synced: i.synced,
    picked: i.picked,
    edited: i.edited,
    toReview: needsReview(i),
    accepted: isAccepted(i),
    reviewed: i.reviewed,
    byAgent: byAgent(i),
    reviewNote: i.reviewNote,
    location: i.location,
    collection: i.collection,
    locationId: i.locationId,
    collectionId: i.collectionId,
    sold: i.sold,
    ebay: i.ebay,
    marketRange: i.marketRange,
    year: i.year,
    plan: i.listingPlan,
  };
}

export type SortKey =
  | "seq"
  | "name"
  | "set"
  | "confidence"
  | "price"
  | "grade"
  | "collection"
  | "location"
  | "title"
  | "category"
  | "condition"
  | "listPrice"
  | "listing";
export interface Sort {
  key: SortKey;
  desc: boolean;
}

const CONFIDENCE_RANK: Record<string, number> = { high: 0, local: 1, agent: 1, medium: 2, low: 3 };
/** A listing's way onto eBay and off it. */
const EBAY_RANK: Record<string, number> = { draft: 0, scheduled: 1, listed: 2, sold: 3, ended: 4 };

/** The price asked for a card's listing: the one set for it, else its offer's, else the one its listing would
 * start from (all of which the listing read from the app says; a row without one has only its offer). */
export function listPrice(r: Pick<Row, "ebay" | "listing">): { value: number; currency: string } | null {
  const l = r.listing;
  if (l?.price != null) return { value: l.price, currency: l.currency };
  return r.ebay?.status && r.ebay.price != null ? { value: r.ebay.price, currency: r.ebay.currency } : null;
}

function sortValue(r: Row, key: SortKey): string | number | null {
  switch (key) {
    case "seq":
      return r.seq;
    case "name":
      return r.name.toLowerCase() || null;
    case "set":
      return r.setName.toLowerCase() || null;
    case "confidence":
      return r.confidence ? (CONFIDENCE_RANK[r.confidence] ?? null) : null;
    case "price":
      return r.price;
    case "grade":
      return r.grade;
    case "collection":
      return r.collection?.toLowerCase() || null;
    case "location":
      return r.location?.toLowerCase() || null;
    case "title":
      return r.listing?.title.toLowerCase() || null;
    case "category":
      return r.listing?.category?.toLowerCase() || null;
    case "condition":
      return r.listing?.condition?.toLowerCase() || null;
    case "listPrice":
      return listPrice(r)?.value ?? null;
    case "listing":
      return r.ebay?.status ? (EBAY_RANK[r.ebay.status] ?? null) : null;
  }
}

/** The rows in `sort` order; cards without the value come last either way. */
export function sortRows(rows: Row[], sort: Sort | null): Row[] {
  if (!sort) return rows;
  const dir = sort.desc ? -1 : 1;
  return [...rows].sort((a, b) => {
    const [x, y] = [sortValue(a, sort.key), sortValue(b, sort.key)];
    if (x == null || y == null) return x == null ? (y == null ? a.seq - b.seq : 1) : -1;
    if (x === y) return a.seq - b.seq;
    return (x < y ? -1 : 1) * dir;
  });
}

export type RowFilter = "all" | "review" | "failed" | "corrected" | "agent";

/** The rows a filter chip and the search box leave. */
export function filterRows(rows: Row[], filter: RowFilter, query = ""): Row[] {
  const q = query.trim().toLowerCase();
  return rows.filter((r) => {
    if (filter === "review" && !r.toReview) return false;
    if (filter === "failed" && r.status !== "error") return false;
    if (filter === "corrected" && !r.picked && !r.edited) return false;
    if (filter === "agent" && !r.byAgent) return false;
    if (!q) return true;
    return [r.name, r.fullName, r.setName, r.cardNumber, r.location ?? "", String(r.seq)].some((v) =>
      v.toLowerCase().includes(q),
    );
  });
}

export function rowFromRemote(r: RemoteItem, seq: number): Row {
  return {
    key: r.id,
    seq,
    thumb: r.thumbnail ?? undefined,
    name: r.name || r.full_name,
    fullName: r.full_name || r.name,
    setName: r.set_name,
    cardNumber: r.card_number,
    idType: r.id_type,
    confidence: r.confidence,
    price: r.price,
    priceCurrency: "USD",
    grade: r.grade ?? null,
    condition: r.grading?.grades?.condition ?? null,
  };
}

function area(o: Json): number {
  if (typeof o?.area === "number") return o.area;
  const b = o?.bound_box;
  return Array.isArray(b) && b.length === 4 ? Math.abs((b[2] - b[0]) * (b[3] - b[1])) : 0;
}

/** One record's main object: the largest identified object that isn't a slab label, else any identified one. */
function mainObject(record: Json): Json | null {
  const objects: Json[] = record?._objects ?? [];
  const sorted = [...objects].sort((a, b) => area(b) - area(a));
  return (
    sorted.find((o) => o?.name !== "Slab Label" && o?._identification) ??
    objects.find((o) => o?._identification) ??
    sorted.find((o) => o?.name !== "Slab Label") ??
    null
  );
}

function recordIdent(record: Json): Json | null {
  return mainObject(record)?._identification ?? record?._identification ?? null;
}

/** The front's card as Ximilar found it turned, if it did: its `Rotation` tag is anything but `rotation_ok`. */
export function rotationOf(response: Json): Rotation | null {
  const tag: Json = mainObject(response?.records?.[0])?._tags?.Rotation?.[0];
  const name = typeof tag?.name === "string" ? tag.name : "";
  if (!name || name === "rotation_ok") return null;
  const known = ["rotated_upside_down", "rotated_left", "rotated_right"] as const;
  const label = (known as readonly string[]).includes(name)
    ? t(`status.rotation.${name as (typeof known)[number]}`)
    : name
        .replace(/^rotated_/, "")
        .replace(/_/g, " ")
        .replace(/^./, (c: string) => c.toUpperCase());
  return { label, tag: name, prob: typeof tag.prob === "number" ? tag.prob : null };
}

export function matchOf(response: Json): { ident: Json | null; slab: Json | null } {
  // Same choice as the Rust side (`recognition::ident_pointer`): when the back was sent too, the side the user
  // picked a candidate on (`_picked`: the pick's distance is larger, so the other side would win again), else
  // the side whose best match is closest; the front on a tie.
  const distance = (ident: Json | null) =>
    ident?.best_match && typeof ident.best_match === "object"
      ? typeof ident.distances?.[0] === "number"
        ? ident.distances[0]
        : Number.MAX_VALUE
      : Infinity;
  let ident: Json | null = null;
  for (const record of response?.records ?? []) {
    const candidate = recordIdent(record);
    if (candidate?._picked === true) {
      ident = candidate;
      break;
    }
    if (candidate && (ident === null || distance(candidate) < distance(ident))) ident = candidate;
  }
  const objects: Json[] = response?.records?.[0]?._objects ?? [];
  const slabObj = objects.find((o) => o?.name === "Slab Label") ?? null;
  const slab = slabObj
    ? {
        ...(slabObj._identification?.best_match ?? {}),
        company: slabObj._tags?.Company?.[0]?.name || slabObj._identification?.best_match?.company,
        tagGrade: slabObj._tags?.Grade?.[0]?.name,
      }
    : null;
  return { ident, slab };
}

const FIELDS: (keyof CardFieldsLike)[] = [
  "setName",
  "setCode",
  "cardNumber",
  "year",
  "series",
  "subcategory",
  "brand",
  "team",
  "serial",
  "features",
];

interface CardFieldsLike {
  setName: string;
  setCode: string;
  cardNumber: string;
  year: string;
  series: string;
  subcategory: string;
  /** Cards Cloud rows have none of these four. */
  brand?: string;
  team?: string;
  serial?: string;
  features?: string;
}

function fields(c: CardFieldsLike): [string, string][] {
  return FIELDS.map((k) => [t(`status.field.${k}`), c[k] ?? ""] as [string, string]).filter(([, v]) => !!v);
}

export function viewFromItem(i: ItemDetail): CardView {
  const { ident, slab } = matchOf(i.recognition?.response);
  const best = ident?.best_match ?? {};
  const images: CardImage[] = [{ label: t("common.front"), src: fileUrl(i.previewPath), path: i.frontPath }];
  const [readBy, gradedBy] = [llmNameOf(i.recognition?.endpoint), llmNameOf(i.grading?.engine)];
  if (i.backPath) images.push({ label: t("common.back_side"), src: fileUrl(i.backPreviewPath), path: i.backPath });
  return {
    title: i.fullName || i.name || (i.idType == null ? basename(i.frontPath) : t("status.noMatch")),
    picked: i.picked,
    edited: i.edited,
    toReview: needsReview(i),
    accepted: isAccepted(i),
    byAgent: byAgent(i),
    reviewNote: i.reviewNote,
    edit: editOf(i),
    status: i.status,
    stage: i.stage,
    error: i.error,
    fields: fields(i),
    idType: i.idType,
    confidence: i.confidence,
    distance: i.distance,
    price: i.price,
    priceCurrency: i.priceCurrency,
    priceStats: best.price_stats ?? [],
    links: best.links ?? {},
    alternatives: candidates(ident?.alternatives, ident?.distances),
    // Ximilar's label has its name and verbal grade too; an agent's or a CSV's is only on the card.
    slab:
      slab ??
      (i.slab && { company: i.slab.company, grade: i.slab.grade, certificate_number: i.slab.certificate || undefined }),
    grade: i.grade,
    condition: i.condition,
    gradingEndpoint: i.grading?.endpoint ?? null,
    gradingRecords: i.grading?.response?.records ?? [],
    gradingNote: i.grading?.engine === "agent" || gradedBy ? String(i.grading.note ?? "") : undefined,
    gradingBy: gradedBy,
    images,
    gradingImages: i.gradingImages.map((p) => ({ label: labelOf(p), src: fileUrl(p), path: p })),
    cropImages: i.cropImages.map((p, n) => ({ label: cropLabelOf(i.crop, n), src: fileUrl(p), path: p })),
    raw: { recognition: i.recognition, grading: i.grading, ...(i.crop ? { crop: i.crop } : {}) },
    via: viaOf(i.recognition),
    rotation: rotationOf(i.recognition?.response),
    local: String(i.recognition?.endpoint ?? "").startsWith("local/")
      ? { model: String(i.recognition.model ?? ""), seconds: i.recognition.seconds ?? null }
      : undefined,
    market: i.market,
    priceNote: i.priceNote,
    agent:
      i.recognition?.endpoint === "agent"
        ? { certainty: i.recognition.certainty ?? null, note: String(i.recognition.note ?? "") }
        : undefined,
    llm: readBy
      ? {
          service: readBy,
          model: String(i.recognition.model ?? ""),
          certainty: i.recognition.certainty ?? null,
          note: String(i.recognition.note ?? ""),
        }
      : undefined,
    tokens: i.inputTokens || i.outputTokens ? { input: i.inputTokens ?? 0, output: i.outputTokens ?? 0 } : undefined,
  };
}

/** The LLM service a stored answer's `llm/<service>` names; one this version doesn't know goes by its id. */
function llmNameOf(engine: unknown): string | undefined {
  const service = /^llm\/(.+)$/.exec(String(engine ?? ""))?.[1];
  return service && (LLM_NAMES[service as LlmService] ?? service);
}

const STANDARD_ENDPOINT = /^collectibles\/v2\/((tcg|sport|comics|slab)_id|analyze)$/;

function viaOf(recognition: Json): string | undefined {
  if (!recognition) return undefined;
  const endpoint = String(recognition.endpoint ?? "");
  const parts = [
    recognition.sides?.length > 1 && t("status.via.frontBack"),
    recognition.magic_ai_used && t("status.via.magicAi"),
    recognition.skip_detection && t("status.via.wholeImage"),
    recognition.id_type && !STANDARD_ENDPOINT.test(endpoint) && endpoint,
  ].filter(Boolean);
  return parts.length ? parts.join(" · ") : undefined;
}

/** The nth saved crop is of the nth side that was cropped: one with Ximilar's picture, or with the corners the
 * local model or an agent found (a side no card was found on has neither). */
export function cropLabelOf(crop: Json, n: number): string {
  const sides = ((crop?.response?.records ?? []) as Json[]).filter((r) => r?._img_url || r?.corners);
  return sides[n]?._id === "back" ? t("status.image.cropBack") : t("status.image.cropFront");
}

function labelOf(path: string): string {
  if (path.includes("exact")) return t("status.image.exact");
  if (path.includes("clean")) return t("status.image.clean");
  if (path.includes("full")) return t("status.image.full");
  return t("status.image.result");
}

export function viewFromRemote(r: RemoteItem): CardView {
  return {
    title: r.full_name || r.name || t("status.noMatch"),
    fields: fields({
      setName: r.set_name,
      setCode: r.set_code,
      cardNumber: r.card_number,
      year: r.year,
      series: r.series,
      subcategory: r.subcategory,
    }),
    idType: r.id_type,
    confidence: r.confidence,
    distance: r.distance,
    price: r.price,
    priceCurrency: "USD",
    priceStats: r.price_stats ?? [],
    links: r.links ?? {},
    alternatives: candidates(r.alternatives),
    slab: null,
    grade: r.grade ?? null,
    condition: r.grading?.grades?.condition ?? null,
    gradingEndpoint: r.grading?.endpoint ?? null,
    gradingRecords: r.grading?.records ?? [],
    images: r.image ? [{ label: t("status.image.card"), src: r.image }] : [],
    gradingImages: [],
    cropImages: [],
    raw: r,
  };
}
