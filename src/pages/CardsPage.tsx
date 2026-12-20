// Every identified card of every local session, as two pages. Cards: search, filter, totals, where cards are
// kept, the collection they are in, whether they sold, and how many of each there are. Marketplaces
// (`MarketplacesPage`, the "listings" layout): each card as its eBay listing (title, category, price, options,
// where it is on eBay), typed over in the row, and ticked cards are prepared, updated, published and taken off
// eBay, whatever sessions they are of.

import clsx from "clsx";
import {
  Bookmark,
  BookmarkPlus,
  Bot,
  CalendarClock,
  CircleQuestionMark,
  Check,
  Columns3,
  ExternalLink,
  Folder,
  LoaderCircle,
  MapPin,
  Pencil,
  RefreshCw,
  RotateCw,
  Search,
  Send,
  SlidersHorizontal,
  Store,
  Tag,
  Trash2,
  Undo2,
  X,
} from "lucide-react";
import { useEffect, useMemo, useRef, useState, type ReactNode } from "react";
import { Link, useLocation } from "react-router-dom";
import BulkEditDialog from "../components/BulkEditDialog";
import DetailPanel from "../components/DetailPanel";
import { ebayJobLabels, EbayListDialog, EbayPublishDialog, EbaySection } from "../components/Ebay";
import {
  CardStock,
  CollectionDialog,
  CollectionDot,
  colorsOf,
  groupByName,
  LabelDialog,
  SoldDialog,
  useInventory,
} from "../components/Inventory";
import ListingOptionsDialog from "../components/ListingOptions";
import Menu from "../components/Menu";
import Modal, { ErrorNote } from "../components/Modal";
import Select, { type SelectOption } from "../components/Select";
import { ConfirmDialog } from "../components/SessionActions";
import SessionTable, { type TableEdit } from "../components/SessionTable";
import { toast, toastError, turnUpright } from "../components/Toast";
import {
  api,
  errorText,
  NO_GROUP,
  onEbayProgress,
  onItemUpdated,
  type CardFilter,
  type CardGroup,
  type CardLayout,
  type CardQuery,
  type CardSearch,
  type EbayPreview,
  type EbayProgress,
  type ItemDetail,
  type ItemSummary,
  type OnEbay,
  type SavedView,
  type Stock,
} from "../lib/api";
import {
  cardColumnLabel,
  cardColumns,
  COLUMNS_OF,
  NEED_LISTING,
  USUAL_COLUMNS,
  type CardColumn,
} from "../lib/cardColumns";
import { editOf, rowFromItem, sortRows, viewFromItem, type Sort, type SortKey } from "../lib/cardview";
import { rich, useT } from "../i18n";
import { amounts } from "../lib/format";
import { SEARCH_FIELD } from "../lib/shortcuts";

const FILTERS: CardFilter[] = ["all", "review", "graded", "duplicates", "agent"];
// The Marketplaces page says where a card is on eBay with its own filter, so its stock has no "on eBay".
const STOCKS: Record<CardLayout, Stock[]> = {
  cards: ["in_stock", "listed", "unlisted", "sold", "to_pick", "all"],
  listings: ["in_stock", "sold", "to_pick", "all"],
};
const ON_EBAY: OnEbay[] = ["", "off_ebay", "prepared", "scheduled", "live", "ended", "refused"];
/** How many cards one search brings; "Show more" brings the next ones. */
const PAGE = 1000;
/** The Select value for "any collection" or "any location": no name is it. */
const ANY = "\u0000";
/** The page as it opens: the cards in stock. */
const START: CardQuery = {
  text: "",
  filter: "all",
  stock: "in_stock",
  collectionId: null,
  locationId: null,
  ebay: "",
};

const sameQuery = (a: CardQuery, b: CardQuery) =>
  a.text.trim() === b.text.trim() &&
  a.filter === b.filter &&
  a.stock === b.stock &&
  a.collectionId === b.collectionId &&
  a.locationId === b.locationId &&
  a.ebay === b.ebay;

/** A saved view's search, whatever wrote it. */
const queryOf = (v: SavedView): CardQuery => ({
  text: v.text ?? "",
  filter: v.filter || "all",
  stock: v.stock || "all",
  collectionId: v.collectionId ?? null,
  locationId: v.locationId ?? null,
  ebay: v.ebay ?? "",
});
/** The table a saved view was looked at in. */
const layoutOf = (v: SavedView): CardLayout => (v.layout === "listings" ? "listings" : "cards");

export default function CardsPage() {
  return <CardsView layout="cards" />;
}

/** The cards as one of the two pages: `cards`, or `listings` (Marketplaces). */
export function CardsView({ layout }: { layout: CardLayout }) {
  const t = useT();
  const listed = layout === "listings";
  // The Collections & Boxes page opens this one on a collection's or a box's cards.
  const from = useLocation().state as { collectionId?: number; locationId?: number } | null;
  const [query, setQuery] = useState<CardQuery>({
    ...START,
    collectionId: from?.collectionId ?? null,
    locationId: from?.locationId ?? null,
  });
  /** Bumped to search again after cards moved, sold or came back. */
  const [asked, setAsked] = useState(0);
  const [result, setResult] = useState<CardSearch | null>(null);
  const [inventory, refreshInventory] = useInventory();
  const collectionColors = useMemo(() => colorsOf(inventory?.collections), [inventory]);
  const locationColors = useMemo(() => colorsOf(inventory?.locations), [inventory]);
  const [views, setViews] = useState<SavedView[]>([]);
  const [error, setError] = useState<string | null>(null);
  const [sort, setSort] = useState<Sort | null>(null);
  const [selected, setSelected] = useState<string | null>(null);
  const [detail, setDetail] = useState<ItemDetail | null>(null);
  const [checked, setChecked] = useState<Set<string>>(new Set());
  const [locating, setLocating] = useState<ItemSummary[] | null>(null);
  /** The ticked cards a text is being added to (their titles, or a field). */
  const [editing, setEditing] = useState<number[] | null>(null);
  const [collecting, setCollecting] = useState<number[] | null>(null);
  const [selling, setSelling] = useState<ItemSummary[] | null>(null);
  /** The table's columns as the settings keep them, and whether they are being chosen. */
  const [columns, setColumns] = useState<CardColumn[]>(USUAL_COLUMNS[layout]);
  const [choosing, setChoosing] = useState(false);
  /** The widths its columns were dragged to: each table's own. */
  const [widths, setWidths] = useState<Record<string, number>>({});
  const resize = (next: Record<string, number>) => {
    setWidths(next);
    api.saveColumnWidths(layout, next).catch(toastError);
  };
  const [savingView, setSavingView] = useState(false);
  /** The cards as their eBay listings, read while a column shows one. */
  const [listings, setListings] = useState<Map<number, EbayPreview>>(new Map());
  const needListing = columns.some((c) => NEED_LISTING.includes(c));
  /** The eBay jobs that run, of any sessions. */
  const [jobs, setJobs] = useState<EbayProgress[]>([]);
  /** Ticked cards whose listings are being prepared, published (or given another start) or taken off eBay. */
  const [preparing, setPreparing] = useState<number[] | null>(null);
  const [publishing, setPublishing] = useState<{ ids: number[]; scheduled?: string | null } | null>(null);
  const [removing, setRemoving] = useState<number[] | null>(null);
  /** The rows whose listing options are open, and the seller's shipping policies by id once eBay was asked. */
  const [optioning, setOptioning] = useState<string[] | null>(null);
  const [policies, setPolicies] = useState<Map<string, string>>(new Map());

  useEffect(() => {
    const timer = setTimeout(
      () =>
        api
          .searchCards(query, PAGE)
          .then((r) => {
            setResult(r);
            setError(null);
          })
          .catch((e) => setError(errorText(e))),
      query.text ? 250 : 0,
    );
    return () => clearTimeout(timer);
  }, [query, asked]);

  useEffect(() => {
    api
      .getSettings()
      .then((s) => {
        setViews(s.cardViews ?? []);
        setColumns(cardColumns(listed ? s.listingColumns : s.cardColumns, layout));
        setWidths(s.columnWidths?.[layout] ?? {});
      })
      .catch(() => {});
  }, [layout, listed]);

  // eBay's jobs: followed while they run, and a job that ends has changed which cards a search finds. What
  // stopped one is its session's to say.
  useEffect(() => {
    api
      .ebayJobs()
      .then(setJobs)
      .catch(() => {});
    const un = onEbayProgress((p) => {
      setJobs((list) => [...list.filter((j) => j.sessionId !== p.sessionId), ...(p.running ? [p] : [])]);
      if (p.running) return;
      setAsked((n) => n + 1);
      api
        .getSession(p.sessionId)
        .then((s) => s.ebayError && toastError(`eBay: ${s.ebayError}`))
        .catch(() => {});
    });
    return () => void un.then((f) => f());
  }, []);

  /** The next cards of the same search, after those shown. */
  const showMore = () =>
    result &&
    api
      .searchCards(query, PAGE, result.cards.length)
      .then((more) => setResult((r) => r && { ...more, cards: [...r.cards, ...more.cards] }))
      .catch((e) => setError(errorText(e)));
  /** Cards moved, sold or came back: what the search shows and the totals are read again. */
  const changed = () => {
    setChecked(new Set());
    setAsked((n) => n + 1);
    refreshInventory();
  };

  const selectedRef = useRef<string | null>(null);
  const needListingRef = useRef(false);
  useEffect(() => {
    selectedRef.current = selected;
    needListingRef.current = needListing;
  }, [selected, needListing]);

  // Edits, picks and accepts from here or elsewhere: patch the card, keep its session and copies; read the open
  // card again, so the panel (and what its buttons do) follows.
  useEffect(() => {
    const un = onItemUpdated((item) => {
      setResult((r) => r && { ...r, cards: r.cards.map((c) => (c.id === item.id ? { ...c, ...item } : c)) });
      if (needListingRef.current)
        api
          .ebayPreviewCards([item.id])
          .then(([now]) => now && setListings((all) => new Map(all).set(now.itemId, now)))
          .catch(() => {});
      if (String(item.id) !== selectedRef.current) return;
      api
        .getItem(item.id)
        // Another card may have been opened meanwhile.
        .then((fresh) => setDetail((d) => (d?.id === fresh.id ? fresh : d)))
        .catch(() => {});
    });
    return () => void un.then((f) => f());
  }, []);

  const cards = useMemo(() => result?.cards ?? [], [result]);
  // Which cards are shown, as one text: a card patched in place isn't a reason to read every listing again.
  const shownIds = useMemo(() => cards.map((c) => c.id).join(","), [cards]);
  useEffect(() => {
    if (!needListing || !shownIds) return;
    let alive = true;
    api
      .ebayPreviewCards(shownIds.split(",").map(Number))
      .then((list) => alive && setListings(new Map(list.map((l) => [l.itemId, l]))))
      .catch(() => {});
    return () => {
      alive = false;
    };
  }, [shownIds, needListing]);
  const rows = useMemo(
    () =>
      sortRows(
        cards.map((c) => ({
          ...rowFromItem(c),
          sessionName: c.sessionName,
          copies: c.copies,
          listing: listings.get(c.id),
        })),
        sort,
      ),
    [cards, sort, listings],
  );
  const byId = useMemo(() => new Map(cards.map((c) => [String(c.id), c])), [cards]);

  const select = (key: string) => {
    setSelected(key);
    api
      .getItem(Number(key))
      .then(setDetail)
      .catch((e) => setError(errorText(e)));
  };
  const at = rows.findIndex((r) => r.key === selected);
  const step = (d: number) => {
    const r = rows[at + d];
    return r ? () => select(r.key) : undefined;
  };

  /** Runs `f` once per session for the ticked cards (the commands work per session). */
  const perSession = async (list: ItemSummary[], f: (sessionId: string, ids: number[]) => Promise<number>) => {
    const groups = new Map<string, number[]>();
    for (const c of list) groups.set(c.sessionId, [...(groups.get(c.sessionId) ?? []), c.id]);
    let n = 0;
    for (const [sessionId, ids] of groups) n += await f(sessionId, ids);
    return n;
  };
  // The ticked cards that are shown: one a new search or filter left out is neither counted nor acted on.
  const checkedRows = rows.filter((r) => checked.has(r.key));
  const checkedCards = checkedRows.map((r) => byId.get(r.key)!);
  const keepShown = (c: Set<string>) => new Set(rows.filter((r) => c.has(r.key)).map((r) => r.key));
  // A new search or filter forgets ticks that are hidden now, so they don't come back ticked with its results.
  const search = (part: Partial<CardQuery>) => {
    setQuery((q) => ({ ...q, ...part }));
    if (checkedRows.length < checked.size) setChecked(keepShown);
  };

  const groupOptions = (groups: CardGroup[], any: string, none: string): SelectOption<string>[] => [
    { value: ANY, label: any },
    { value: String(NO_GROUP), label: none },
    ...groups.map((g) => ({
      value: String(g.id),
      // A collection with a colour shows it, as its badge in the table does.
      label: g.color ? (
        <span className="flex min-w-0 items-center gap-1.5">
          <CollectionDot color={g.color} />
          <span className="truncate">{g.name}</span>
        </span>
      ) : (
        g.name
      ),
      text: g.name,
      badge: <span className="text-xs text-faint tabular-nums">{g.cards}</span>,
    })),
  ];
  // This page's views, and the one shown when the search is one that was saved.
  const pageViews = views.filter((v) => layoutOf(v) === layout);
  const view = pageViews.find((v) => sameQuery(queryOf(v), query));
  const storeViews = (next: SavedView[]) => api.saveCardViews(next).then(setViews);

  const onSort = (key: SortKey) =>
    setSort((s) =>
      s?.key !== key
        ? { key, desc: key === "price" || key === "grade" || key === "listPrice" }
        : s.desc
          ? null
          : { key, desc: true },
    );

  // What eBay can be asked for the ticked cards.
  const unsold = checkedCards.filter((c) => !c.sold);
  const unpublished = checkedCards.filter((c) => c.ebay?.status === "draft");
  const scheduled = checkedCards.filter((c) => c.ebay?.status === "scheduled");
  const onEbay = checkedCards.filter((c) => c.ebay?.status && c.ebay.status !== "sold");
  const changedOnEbay = checkedRows.filter((r) => r.listing?.changed).map((r) => Number(r.key));
  const idsOf = (list: ItemSummary[]) => list.map((c) => c.id);
  /** The Marketplaces table is typed in: a card's fields are the card's, the rest is its listing's. */
  const tableEdit: TableEdit | undefined = listed
    ? {
        card: (row, field, value) => {
          const card = byId.get(row.key);
          return card ? api.updateItem(card.id, { ...editOf(card), [field]: value }) : Promise.resolve();
        },
        listing: (row, edit) => api.planListings([{ itemId: Number(row.key), ...edit }]),
        options: (row) => setOptioning([row.key]),
        policies,
      }
    : undefined;
  const working = jobs.filter((j) => j.action !== "refresh");
  const total = working.reduce((sum, j) => sum + j.total, 0);
  const job = ebayJobLabels()[working.every((j) => j.action === working[0]?.action) ? (working[0]?.action ?? "") : ""];

  return (
    <div className="flex h-full">
      <div className="flex min-w-0 flex-1 flex-col">
        <header className="border-b border-slate-200 px-6 pt-4 pb-3 dark:border-slate-800">
          <div className="flex items-center gap-4">
            <h1 className="text-lg font-semibold">{listed ? t("cards.market.title") : t("cards.title")}</h1>
            {listed && (
              <span className="rounded bg-slate-100 px-1.5 py-0.5 text-xs font-medium text-slate-600 dark:bg-slate-800 dark:text-slate-300">
                eBay
              </span>
            )}
            <span className="flex-1" />
            {result && (
              <span className="text-sm text-faint">
                {rich(t("cards.total", { count: result.total }), {
                  b: (s) => <b className="text-slate-800 tabular-nums dark:text-slate-100">{s}</b>,
                })}
                {result.values.some((m) => m.total > 0) && (
                  <>
                    {" · "}
                    <b className="text-slate-800 tabular-nums dark:text-slate-100">{amounts(result.values)}</b>
                  </>
                )}
              </span>
            )}
          </div>
          <p className="mt-0.5 text-xs text-faint">{listed ? t("cards.market.intro") : t("cards.intro")}</p>
        </header>

        {working.length > 0 && (
          <div className="flex items-center gap-2 border-b border-slate-200 bg-slate-50 px-4 py-1.5 text-xs text-slate-600 dark:border-slate-800 dark:bg-slate-900 dark:text-slate-300">
            <LoaderCircle className="h-3.5 w-3.5 animate-spin text-icon" />
            <span className="flex-1 tabular-nums">
              {total > 0
                ? t("session.ebay.runningProgress", {
                    job,
                    done: working.reduce((sum, j) => sum + j.done, 0),
                    total,
                  })
                : t("session.ebay.running", { job })}
            </span>
            <button
              className="btn px-2 py-0.5 text-xs"
              onClick={() => working.forEach((j) => void api.ebayCancel(j.sessionId))}
              aria-label={t("session.ebay.stopLabel")}
            >
              {t("session.ebay.stop")}
            </button>
          </div>
        )}

        {checkedRows.length > 0 ? (
          <div className="flex flex-wrap items-center gap-2 border-b border-slate-200 bg-accent/5 px-4 py-2 text-sm dark:border-slate-800 dark:bg-accent/10">
            <span className="font-medium">{t("cards.selected", { count: checkedRows.length })}</span>
            <span className="flex-1" />
            {listed ? (
              <>
                <button className="btn px-2 py-1 text-xs" onClick={() => setOptioning(checkedRows.map((r) => r.key))}>
                  <SlidersHorizontal className="h-3.5 w-3.5" /> {t("cards.market.options")}
                </button>
                <button
                  className="btn px-2 py-1 text-xs"
                  onClick={() => setEditing(checkedCards.map((c) => c.id))}
                  title={t("titles.bulk.buttonTitle")}
                >
                  <Pencil className="h-3.5 w-3.5" /> {t("titles.bulk.button")}
                </button>
                <button
                  className="btn px-2 py-1 text-xs"
                  disabled={unsold.length === 0}
                  onClick={() => setPreparing(idsOf(unsold))}
                >
                  <Store className="h-3.5 w-3.5" /> {t("cards.ebay.prepare", { count: unsold.length })}
                </button>
                {changedOnEbay.length > 0 && (
                  <button
                    className="btn px-2 py-1 text-xs"
                    onClick={() => api.ebayUpdate(null, changedOnEbay).catch(toastError)}
                    title={t("cards.market.updateTitle")}
                  >
                    <RefreshCw className="h-3.5 w-3.5" /> {t("cards.market.update", { count: changedOnEbay.length })}
                  </button>
                )}
                <button
                  className="btn px-2 py-1 text-xs"
                  disabled={unpublished.length === 0}
                  title={unpublished.length === 0 ? t("cards.ebay.nothingToPublish") : undefined}
                  onClick={() => setPublishing({ ids: idsOf(unpublished) })}
                >
                  <Send className="h-3.5 w-3.5" /> {t("cards.ebay.publish", { count: unpublished.length })}
                </button>
                {scheduled.length > 0 && (
                  <button
                    className="btn px-2 py-1 text-xs"
                    onClick={() =>
                      setPublishing({ ids: idsOf(scheduled), scheduled: scheduled[0].ebay?.startsAt ?? "" })
                    }
                  >
                    <CalendarClock className="h-3.5 w-3.5" /> {t("cards.ebay.reschedule", { count: scheduled.length })}
                  </button>
                )}
                {onEbay.length > 0 && (
                  <button className="btn btn-danger px-2 py-1 text-xs" onClick={() => setRemoving(idsOf(onEbay))}>
                    <Trash2 className="h-3.5 w-3.5" /> {t("cards.ebay.remove", { count: onEbay.length })}
                  </button>
                )}
              </>
            ) : (
              <>
                {checkedRows.some((r) => !r.reviewed || r.byAgent) && (
                  <button
                    className="btn px-2 py-1 text-xs"
                    onClick={() =>
                      perSession(checkedCards, (s, ids) => api.reviewItems(s, ids))
                        .then((n) => toast(t("cards.accepted", { count: n })))
                        .catch(toastError)
                    }
                  >
                    <Check className="h-3.5 w-3.5" /> {t("cards.accept")}
                  </button>
                )}
                {checkedRows.some((r) => r.accepted) && (
                  <button
                    className="btn px-2 py-1 text-xs"
                    onClick={() =>
                      perSession(checkedCards, (s, ids) => api.reviewItems(s, ids, false))
                        .then((n) => toast(t("cards.unaccepted", { count: n })))
                        .catch(toastError)
                    }
                    title={t("cards.unacceptTitle")}
                  >
                    <Undo2 className="h-3.5 w-3.5" /> {t("cards.unaccept")}
                  </button>
                )}
                <button
                  className="btn px-2 py-1 text-xs"
                  onClick={() => setEditing(checkedCards.map((c) => c.id))}
                  title={t("titles.bulk.buttonTitle")}
                >
                  <Pencil className="h-3.5 w-3.5" /> {t("titles.bulk.button")}
                </button>
                <button className="btn px-2 py-1 text-xs" onClick={() => setLocating(checkedCards)}>
                  <MapPin className="h-3.5 w-3.5" /> {t("cards.setLocation")}
                </button>
                <button className="btn px-2 py-1 text-xs" onClick={() => setCollecting(checkedCards.map((c) => c.id))}>
                  <Folder className="h-3.5 w-3.5" /> {t("inventory.collection.set")}
                </button>
                {checkedCards.some((c) => !c.sold) && (
                  <button
                    className="btn px-2 py-1 text-xs"
                    onClick={() => setSelling(checkedCards.filter((c) => !c.sold))}
                  >
                    <Tag className="h-3.5 w-3.5" /> {t("inventory.sold.mark")}
                  </button>
                )}
                {checkedCards.some((c) => c.sold) && (
                  <button
                    className="btn px-2 py-1 text-xs"
                    onClick={() =>
                      api
                        .restockItems(checkedCards.filter((c) => c.sold).map((c) => c.id))
                        .then((n) => {
                          changed();
                          toast(t("inventory.sold.restocked", { count: n }));
                        })
                        .catch(toastError)
                    }
                  >
                    <Undo2 className="h-3.5 w-3.5" /> {t("inventory.sold.restock")}
                  </button>
                )}
                <button
                  className="btn px-2 py-1 text-xs"
                  onClick={() => turnUpright(checkedCards.map((c) => c.id))}
                  title={t("cards.turnUprightTitle")}
                >
                  <RotateCw className="h-3.5 w-3.5" /> {t("cards.turnUpright")}
                </button>
              </>
            )}
            <button
              className="btn btn-ghost px-1.5"
              onClick={() => setChecked(new Set())}
              aria-label={t("cards.clearSelection")}
            >
              <X className="h-4 w-4" />
            </button>
          </div>
        ) : (
          <div className="border-b border-slate-200 dark:border-slate-800">
            <div className="flex items-center gap-1.5 px-4 pt-2">
              {listed
                ? ON_EBAY.map((key) => (
                    <Chip key={key} on={query.ebay === key} onClick={() => search({ ebay: key })}>
                      {t(`inventory.onEbay.${key || "any"}`)}
                    </Chip>
                  ))
                : FILTERS.map((key) => (
                    <Chip key={key} on={query.filter === key} onClick={() => search({ filter: key })}>
                      {key === "review" && <CircleQuestionMark className="h-3.5 w-3.5" />}
                      {key === "agent" && <Bot className="h-3.5 w-3.5" />}
                      {t(`cards.filter.${key}`)}
                    </Chip>
                  ))}
              <span className="flex-1" />
              <label className="relative">
                <Search className="pointer-events-none absolute top-1/2 left-2 h-3.5 w-3.5 -translate-y-1/2 text-icon" />
                <input
                  className="input w-64 py-1 pl-7 text-sm"
                  placeholder={t("cards.searchPlaceholder")}
                  value={query.text}
                  onChange={(e) => search({ text: e.target.value })}
                  onKeyDown={(e) => e.key === "Escape" && search({ text: "" })}
                  aria-label={t("cards.search")}
                  {...SEARCH_FIELD}
                  autoFocus
                />
              </label>
            </div>
            <div className="flex flex-wrap items-center gap-2 px-4 py-2">
              <Select
                className="w-40 py-1 text-sm"
                aria-label={t("inventory.stock.label")}
                value={query.stock}
                onChange={(stock) => search({ stock })}
                options={STOCKS[layout].map((value) => ({ value, label: t(`inventory.stock.${value}`) }))}
              />
              <Select
                className="w-48 py-1 text-sm"
                aria-label={t("inventory.collection.label")}
                value={query.collectionId === null ? ANY : String(query.collectionId)}
                onChange={(v) => search({ collectionId: v === ANY ? null : Number(v) })}
                options={groupOptions(
                  inventory?.collections ?? [],
                  t("inventory.collection.any"),
                  t("inventory.collection.none"),
                )}
              />
              <Select
                className="w-48 py-1 text-sm"
                aria-label={t("inventory.location.label")}
                value={query.locationId === null ? ANY : String(query.locationId)}
                onChange={(v) => search({ locationId: v === ANY ? null : Number(v) })}
                options={groupOptions(
                  inventory?.locations ?? [],
                  t("inventory.location.any"),
                  t("inventory.location.none"),
                )}
              />
              <span className="flex-1" />
              <button className="btn" onClick={() => setChoosing(true)} title={t("inventory.columns.title")}>
                <Columns3 className="h-4 w-4" /> {t("inventory.columns.label")}
              </button>
              <Menu
                label={t("inventory.views.label")}
                items={[
                  ...pageViews.map((v) => ({
                    label: v.name,
                    icon: v.id === view?.id ? Check : Bookmark,
                    onClick: () => search(queryOf(v)),
                  })),
                  { label: t("inventory.views.save"), icon: BookmarkPlus, onClick: () => setSavingView(true) },
                  !!view && {
                    label: t("inventory.views.remove", { name: view.name }),
                    icon: Trash2,
                    danger: true,
                    onClick: () =>
                      void storeViews(views.filter((v) => v.id !== view.id))
                        .then(() => toast(t("inventory.views.removed", { name: view.name })))
                        .catch(toastError),
                  },
                ]}
              >
                <Bookmark className="h-4 w-4" /> {view?.name ?? t("inventory.views.label")}
              </Menu>
            </div>
          </div>
        )}

        {error && (
          <div className="px-4 pt-3">
            <ErrorNote>{error}</ErrorNote>
          </div>
        )}
        {result && result.total > result.cards.length && (
          <p className="flex items-center gap-3 border-b border-slate-200 bg-slate-50 px-4 py-1.5 text-xs text-faint dark:border-slate-800 dark:bg-slate-900">
            <span className="flex-1">{t("cards.showingNewest", { count: result.cards.length })}</span>
            <button className="btn px-2 py-0.5 text-xs" onClick={() => void showMore()}>
              {t("inventory.showMore")}
            </button>
          </p>
        )}

        <div className="min-h-0 flex-1">
          {rows.length > 0 ? (
            <SessionTable
              rows={rows}
              selected={selected}
              onSelect={select}
              showStatus={false}
              columns={columns}
              widths={widths}
              onResize={resize}
              collectionColors={collectionColors}
              locationColors={locationColors}
              checked={checked}
              onCheck={(key) =>
                setChecked((c) => {
                  const next = keepShown(c);
                  if (next.has(key)) next.delete(key);
                  else next.add(key);
                  return next;
                })
              }
              onCheckAll={() =>
                setChecked((c) => (rows.every((r) => c.has(r.key)) ? new Set() : new Set(rows.map((r) => r.key))))
              }
              sort={sort}
              onSort={onSort}
              edit={tableEdit}
            />
          ) : (
            result && (
              <div className="flex h-full flex-col items-center justify-center gap-2 text-sm text-faint">
                {!sameQuery(query, START) ? (
                  t("cards.noMatch")
                ) : (
                  <>
                    {t("cards.empty")}
                    <Link to="/sessions" className="btn">
                      {t("cards.goToSessions")}
                    </Link>
                  </>
                )}
              </div>
            )
          )}
        </div>
      </div>

      {detail && selected && (
        <DetailPanel
          key={selected}
          view={viewFromItem(detail)}
          position={at >= 0 ? t("cards.position", { at: at + 1, count: rows.length }) : undefined}
          onPrev={step(-1)}
          onNext={step(1)}
          onClose={() => {
            setSelected(null);
            setDetail(null);
          }}
          onAccept={() =>
            api
              .reviewItems(detail.sessionId, [detail.id])
              .then(() => step(1)?.())
              .catch(toastError)
          }
          onUnaccept={() => api.reviewItems(detail.sessionId, [detail.id], false).catch(toastError)}
          listing={{ id: detail.id, rev: detail.updatedAt }}
          onEdit={(edit) => api.updateItem(detail.id, edit).then(setDetail)}
          onTurn={() =>
            api
              .turnItem(detail.id)
              .then((d) => {
                setDetail(d);
                toast(t("cards.turned"));
              })
              .catch(toastError)
          }
          onPick={
            detail.status === "done" || detail.status === "grading"
              ? (index) =>
                  api
                    .selectMatch(detail.id, index)
                    .then(setDetail)
                    .catch((e) => setError(errorText(e)))
              : undefined
          }
          ebay={
            detail.ebay && (
              <EbaySection
                listing={detail.ebay}
                busy={jobs.some((j) => j.sessionId === detail.sessionId)}
                onPublish={() =>
                  setPublishing({
                    ids: [detail.id],
                    scheduled: detail.ebay?.status === "scheduled" ? (detail.ebay.startsAt ?? "") : null,
                  })
                }
                onRemove={() => api.ebayRemove(null, [detail.id]).catch(toastError)}
              />
            )
          }
          extra={
            <>
              <CardStock card={detail} collections={inventory?.collections ?? []} />
              <Link
                to={`/sessions/${detail.sessionId}`}
                className="flex items-center gap-1 text-xs font-medium text-accent hover:underline dark:text-blue-400"
              >
                <ExternalLink className="h-3.5 w-3.5" />{" "}
                {t("cards.inSession", { name: byId.get(selected)?.sessionName ?? "" })}
              </Link>
            </>
          }
        />
      )}

      {editing && (
        <BulkEditDialog itemIds={editing} onClose={() => setEditing(null)} onDone={() => setChecked(new Set())} />
      )}
      {preparing && <EbayListDialog sessionId={null} itemIds={preparing} onClose={() => setPreparing(null)} />}
      {publishing && (
        <EbayPublishDialog
          sessionId={null}
          ids={publishing.ids}
          count={publishing.ids.length}
          scheduled={publishing.scheduled}
          onClose={() => setPublishing(null)}
        />
      )}
      {optioning && (
        <ListingOptionsDialog
          rows={rows.filter((r) => optioning.includes(r.key))}
          onClose={() => setOptioning(null)}
          onPolicies={(list) => setPolicies(new Map(list.map((p) => [p.id, p.name])))}
        />
      )}
      {removing && (
        <ConfirmDialog
          title={t("cards.ebay.removeTitle", { count: removing.length })}
          confirm={t("cards.ebay.removeConfirm")}
          onClose={() => setRemoving(null)}
          onConfirm={() => api.ebayRemove(null, removing).then(() => setRemoving(null))}
        >
          {t("cards.ebay.removeText")}
        </ConfirmDialog>
      )}
      {locating && (
        <LabelDialog
          title={t("cards.location.title", { count: locating.length })}
          hint={t("cards.location.hint")}
          confirm={t("cards.location.confirm")}
          suggestions={inventory?.locations ?? []}
          onClose={() => setLocating(null)}
          onSave={(location) =>
            groupByName(
              "location",
              locating.map((c) => c.id),
              location,
            ).then((n) => {
              changed();
              toast(t("cards.location.done", { count: n, location: location.trim() }));
            })
          }
        />
      )}
      {collecting && (
        <CollectionDialog
          itemIds={collecting}
          collections={inventory?.collections ?? []}
          onClose={() => setCollecting(null)}
          onDone={changed}
        />
      )}
      {selling && <SoldDialog cards={selling} onClose={() => setSelling(null)} onDone={changed} />}
      {choosing && (
        <ColumnsDialog
          shown={columns}
          all={COLUMNS_OF[layout]}
          usual={USUAL_COLUMNS[layout]}
          layout={layout}
          sized={Object.keys(widths).length > 0}
          onWidths={() => resize({})}
          onClose={() => setChoosing(false)}
          onSave={(next) => api.saveCardColumns(next, listed).then((kept) => setColumns(cardColumns(kept, layout)))}
        />
      )}
      {savingView && (
        <LabelDialog
          title={t("inventory.views.saveTitle")}
          hint={t("inventory.views.saveHint")}
          confirm={t("common.save")}
          onClose={() => setSavingView(false)}
          onSave={(name) =>
            storeViews([...views, { ...query, layout, id: "", name }]).then(() =>
              toast(t("inventory.views.saved", { name })),
            )
          }
        />
      )}
    </div>
  );
}

function Chip({ on, onClick, children }: { on: boolean; onClick: () => void; children: ReactNode }) {
  return (
    <button
      className={clsx(
        "inline-flex items-center gap-1 rounded-full px-2.5 py-0.5 text-xs font-medium",
        on
          ? "bg-accent text-white"
          : "bg-slate-100 text-slate-600 hover:bg-slate-200 dark:bg-slate-800 dark:text-slate-300 dark:hover:bg-slate-700",
      )}
      onClick={onClick}
    >
      {children}
    </button>
  );
}

/** Chooses the columns of the table. The card itself (picture, number, name) is always shown. */
function ColumnsDialog({
  shown,
  all,
  usual: usualColumns,
  layout,
  sized,
  onWidths,
  onClose,
  onSave,
}: {
  shown: CardColumn[];
  /** The columns this table has. */
  all: CardColumn[];
  /** What this table shows until the user chooses. */
  usual: CardColumn[];
  layout: CardLayout;
  /** A column was dragged to a width of the user's; `onWidths` gives them all the table's own back. */
  sized: boolean;
  onWidths: () => void;
  onClose: () => void;
  /** The chosen columns; null = the usual ones again. */
  onSave: (columns: CardColumn[] | null) => Promise<unknown>;
}) {
  const t = useT();
  const [chosen, setChosen] = useState<Set<CardColumn>>(new Set(shown));
  const [error, setError] = useState<string | null>(null);
  const save = (columns: CardColumn[] | null) =>
    void onSave(columns)
      .then(onClose)
      .catch((e) => setError(errorText(e)));
  const usual = all.every((c) => chosen.has(c) === usualColumns.includes(c));
  return (
    <Modal
      title={t("inventory.columns.title")}
      width="max-w-sm"
      onClose={onClose}
      footer={
        <>
          <button className="btn mr-auto" onClick={() => setChosen(new Set(usualColumns))} disabled={usual}>
            {t("inventory.columns.reset")}
          </button>
          <button className="btn" onClick={onClose}>
            {t("common.cancel")}
          </button>
          <button
            className="btn btn-primary"
            // The usual ones are stored as no choice, so a later version's usual columns reach this user too.
            onClick={() => save(usual ? null : all.filter((c) => chosen.has(c)))}
          >
            {t("common.save")}
          </button>
        </>
      }
    >
      <p className="mb-3 text-xs text-faint">{t("inventory.columns.hint")}</p>
      <ul className="space-y-1">
        {all.map((column) => (
          <li key={column}>
            <label className="flex items-center gap-2.5 rounded-md px-1 py-1 text-sm hover:bg-slate-50 dark:hover:bg-slate-900">
              <input
                type="checkbox"
                className="h-4 w-4 accent-[var(--color-accent)]"
                checked={chosen.has(column)}
                onChange={(e) =>
                  setChosen((was) => {
                    const next = new Set(was);
                    if (e.target.checked) next.add(column);
                    else next.delete(column);
                    return next;
                  })
                }
              />
              {cardColumnLabel(column, layout)}
            </label>
          </li>
        ))}
      </ul>
      <div className="mt-4 flex items-center gap-3 border-t border-slate-200 pt-3 dark:border-slate-800">
        <p className="flex-1 text-xs text-faint">{t("inventory.columns.widths")}</p>
        <button className="btn shrink-0" onClick={onWidths} disabled={!sized}>
          {t("inventory.columns.resetWidths")}
        </button>
      </div>
      <ErrorNote>{error}</ErrorNote>
    </Modal>
  );
}
