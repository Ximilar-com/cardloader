import { useVirtualizer } from "@tanstack/react-virtual";
import clsx from "clsx";
import { ArrowDown, ArrowUp, Cloud, ImageOff } from "lucide-react";
import { useEffect, useMemo, useRef, useState, type ReactNode } from "react";
import { useT } from "../i18n";
import { NO_GROUP, type EbayPreview, type ListingEdit, type PriceRange, type SlabLabel } from "../lib/api";
import type { CardColumn } from "../lib/cardColumns";
import { listPrice, type Row, type Sort, type SortKey } from "../lib/cardview";
import { day, grade, price, shortPrice } from "../lib/format";
import { EbayBadge, EbayState } from "./Ebay";
import { CollectionBadge, SoldChip } from "./Inventory";
import { conditions, parsePrice } from "./PricedCards";
import StatusChip, { AcceptedMark, AgentMark, ConfidenceChip, EditedChip, PickedChip, ReviewMark } from "./StatusChip";
import Tip from "./Tip";
import { CustomTitleMark, leftOutText, TitleCount } from "./TitleParts";
import { toastError } from "./Toast";

/** A card's fields that are typed over in its row. */
export type RowField = "name" | "setName" | "cardNumber" | "year" | "title";

/** A table whose cells are typed over in place (the Marketplaces page's). */
export interface TableEdit {
  /** Saves a card's field; an empty title is the automatic one again. */
  card: (row: Row, field: RowField, value: string) => Promise<unknown>;
  /** Saves what its eBay listing asks. */
  listing: (row: Row, edit: Omit<ListingEdit, "itemId">) => Promise<unknown>;
  /** Opens the row's listing options (condition, Best Offer, shipping). */
  options: (row: Row) => void;
  /** The shipping policies' names by id, once they were read. */
  policies?: Map<string, string>;
}

/** Card and set take the spare width, unless conditions or slabs need it: they are words, not a number. */
function gridColumns(shown: CardColumn[], wordy: boolean, checks: boolean): string {
  const width: Record<CardColumn, string> = {
    // A listing's title is read whole: 80 characters on two lines.
    title: "minmax(260px,2.4fr)",
    set: wordy ? "minmax(100px,1fr)" : "minmax(110px,1.2fr)",
    year: "72px",
    collection: "minmax(84px,0.7fr)",
    location: "minmax(84px,0.7fr)",
    session: "minmax(96px,0.9fr)",
    category: "minmax(150px,1fr)",
    specifics: "minmax(180px,1.6fr)",
    condition: "minmax(140px,0.9fr)",
    match: "76px",
    price: "84px",
    ebay: "124px",
    listPrice: "104px",
    offers: "148px",
    shipping: "minmax(104px,0.8fr)",
    grade: wordy ? "minmax(68px,0.6fr)" : "52px",
    slab: "minmax(72px,0.7fr)",
    sold: "104px",
    listing: "132px",
    status: "136px",
  };
  return [
    ...(checks ? ["16px"] : []),
    "44px",
    "32px",
    wordy ? "minmax(110px,1.2fr)" : "minmax(130px,1.5fr)",
    ...shown.map((c) => width[c]),
  ].join(" ");
}
const ROW_HEIGHT = 56;

export default function SessionTable({
  rows,
  selected,
  onSelect,
  fresh,
  follow,
  showStatus = true,
  showSlab = false,
  columns: chosen,
  collectionColors,
  locationColors,
  cropping = false,
  checked,
  onCheck,
  onCheckAll,
  sort,
  onSort,
  edit,
}: {
  rows: Row[];
  selected: string | null;
  onSelect: (key: string) => void;
  /** Rows that just arrived: they animate in. */
  fresh?: Set<string>;
  /** Keep the newest row in view. */
  follow?: boolean;
  showStatus?: boolean;
  /** A column for the graded slab's company and grade. */
  showSlab?: boolean;
  /** The columns to show, where the user chooses them (the Cards page). Without: a session's own, where the
   * slab column is `showSlab` and the eBay range has one once a card has a range. */
  columns?: CardColumn[];
  /** The colours of the collections' badges, by the collection's name in lower case. */
  collectionColors?: Map<number, string>;
  /** The same for the boxes (locations): one with a colour is shown as its badge. */
  locationColors?: Map<number, string>;
  /** The rows are a crop session's cards. */
  cropping?: boolean;
  /** Rows ticked for a bulk action; with `onCheck`, a checkbox column. Shift extends a range. */
  checked?: Set<string>;
  onCheck?: (key: string, range: boolean) => void;
  onCheckAll?: () => void;
  /** With `onSort`, the headers sort the rows (the caller orders them). */
  sort?: Sort | null;
  onSort?: (key: SortKey) => void;
  /** With it, a card's name, set, number, year, listing title and price are typed over in the row. */
  edit?: TableEdit;
}) {
  const t = useT();
  const checks = !!onCheck;
  const hasRange = useMemo(() => rows.some((r) => r.marketRange), [rows]);
  const shown = useMemo<CardColumn[]>(
    () =>
      chosen ?? [
        "set",
        "match",
        "price",
        ...(hasRange ? (["ebay"] as const) : []),
        "grade",
        ...(showSlab ? (["slab"] as const) : []),
        "status",
      ],
    [chosen, hasRange, showSlab],
  );
  const has = (column: CardColumn) => shown.includes(column);
  const wordy = useMemo(
    () => shown.includes("slab") || (shown.includes("grade") && rows.some((r) => r.grade == null && r.condition)),
    [shown, rows],
  );
  const columns = { gridTemplateColumns: gridColumns(shown, wordy, checks) };
  const allChecked = !!checked && rows.length > 0 && rows.every((r) => checked.has(r.key));
  const parent = useRef<HTMLDivElement>(null);
  // eslint-disable-next-line react-hooks/incompatible-library
  const virtualizer = useVirtualizer({
    count: rows.length,
    getScrollElement: () => parent.current,
    estimateSize: () => ROW_HEIGHT,
    overscan: 12,
  });

  useEffect(() => {
    if (follow && rows.length) virtualizer.scrollToIndex(rows.length - 1, { align: "end" });
  }, [follow, rows.length, virtualizer]);

  // Arrow keys (and J/K) move the selection.
  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      const down = e.key === "ArrowDown" || e.key === "j";
      if (!(down || e.key === "ArrowUp" || e.key === "k") || !rows.length) return;
      if (e.metaKey || e.ctrlKey || e.altKey) return;
      if ((e.target as HTMLElement)?.closest("input, textarea, select, [role=dialog]")) return;
      e.preventDefault();
      const i = rows.findIndex((r) => r.key === selected);
      const next = i < 0 ? 0 : Math.min(rows.length - 1, Math.max(0, i + (down ? 1 : -1)));
      onSelect(rows[next].key);
      virtualizer.scrollToIndex(next);
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [rows, selected, onSelect, virtualizer]);

  return (
    <div className="flex h-full min-h-0 flex-col">
      <div
        style={columns}
        className="grid shrink-0 items-center gap-3 border-b border-slate-200 bg-slate-50 px-4 py-2 text-2xs font-medium tracking-wide text-faint uppercase dark:border-slate-800 dark:bg-slate-900"
      >
        {checks && (
          <input
            type="checkbox"
            className="h-4 w-4 accent-[var(--color-accent)]"
            checked={allChecked}
            onChange={() => onCheckAll?.()}
            aria-label={t("sessions.table.selectAll")}
          />
        )}
        <span />
        <Header k="seq" sort={sort} onSort={onSort}>
          #
        </Header>
        <Header k="name" sort={sort} onSort={onSort}>
          {t("sessions.table.card")}
        </Header>
        {shown.map((column) => {
          switch (column) {
            case "title":
              return (
                <Header key={column} k="title" sort={sort} onSort={onSort}>
                  {t("inventory.columns.listingTitle")}
                </Header>
              );
            case "category":
              return (
                <Header key={column} k="category" sort={sort} onSort={onSort}>
                  {t("inventory.columns.category")}
                </Header>
              );
            case "specifics":
              return <span key={column}>{t("inventory.columns.specifics")}</span>;
            case "condition":
              return (
                <Header key={column} k="condition" sort={sort} onSort={onSort}>
                  {t("inventory.columns.condition")}
                </Header>
              );
            case "listPrice":
              return (
                <Header key={column} k="listPrice" sort={sort} onSort={onSort} right>
                  {t("inventory.columns.listPrice")}
                </Header>
              );
            case "listing":
              return (
                <Header key={column} k="listing" sort={sort} onSort={onSort}>
                  {t("inventory.columns.listing")}
                </Header>
              );
            case "set":
              return (
                <Header key={column} k="set" sort={sort} onSort={onSort}>
                  {t("sessions.table.setNo")}
                </Header>
              );
            case "year":
              return <span key={column}>{t("inventory.columns.year")}</span>;
            case "offers":
              return <span key={column}>{t("inventory.columns.offers")}</span>;
            case "shipping":
              return <span key={column}>{t("inventory.columns.shipping")}</span>;
            case "collection":
              return (
                <Header key={column} k="collection" sort={sort} onSort={onSort}>
                  {t("inventory.collection.label")}
                </Header>
              );
            case "location":
              return (
                <Header key={column} k="location" sort={sort} onSort={onSort}>
                  {t("inventory.location.label")}
                </Header>
              );
            case "session":
              return <span key={column}>{t("inventory.columns.session")}</span>;
            case "match":
              return (
                <Header key={column} k="confidence" sort={sort} onSort={onSort}>
                  {t("sessions.table.match")}
                </Header>
              );
            case "price":
              return (
                <Header key={column} k="price" sort={sort} onSort={onSort} right>
                  {t("sessions.table.price")}
                </Header>
              );
            case "ebay":
              return (
                <span key={column} className="text-right">
                  {t("sessions.table.ebayRange")}
                </span>
              );
            case "grade":
              return (
                <Header key={column} k="grade" sort={sort} onSort={onSort} right>
                  {t("sessions.table.grade")}
                </Header>
              );
            case "slab":
              return (
                <span key={column} className="pl-2">
                  {t("sessions.table.slab")}
                </span>
              );
            case "sold":
              return (
                <span key={column} className="text-right">
                  {t("inventory.columns.sold")}
                </span>
              );
            case "status":
              return <span key={column}>{showStatus ? t("sessions.table.status") : ""}</span>;
          }
        })}
      </div>
      <div ref={parent} className="min-h-0 flex-1 overflow-y-auto">
        <div style={{ height: virtualizer.getTotalSize(), position: "relative" }}>
          {virtualizer.getVirtualItems().map((v) => {
            const r = rows[v.index];
            return (
              <div
                key={r.key}
                onClick={() => onSelect(r.key)}
                style={{
                  position: "absolute",
                  top: 0,
                  left: 0,
                  right: 0,
                  height: v.size,
                  transform: `translateY(${v.start}px)`,
                  ...columns,
                }}
                className={clsx(
                  "grid cursor-pointer items-center gap-3 border-b border-slate-100 px-4 text-sm dark:border-slate-900",
                  r.key === selected
                    ? "tinted bg-accent/10 dark:bg-accent/20"
                    : checked?.has(r.key)
                      ? "tinted bg-accent/5 dark:bg-accent/10"
                      : "hover:bg-slate-50 dark:hover:bg-slate-900",
                  fresh?.has(r.key) && "row-new",
                )}
              >
                {checks && (
                  <input
                    type="checkbox"
                    className="h-4 w-4 accent-[var(--color-accent)]"
                    checked={checked?.has(r.key) ?? false}
                    onClick={(e) => {
                      e.stopPropagation();
                      onCheck?.(r.key, e.shiftKey);
                    }}
                    onChange={() => {}}
                    aria-label={t("sessions.table.selectCard", { seq: r.seq })}
                  />
                )}
                <Thumb src={r.thumb} />
                <span className="text-xs text-faint tabular-nums">{r.seq}</span>
                <span className="min-w-0">
                  <span className="flex min-w-0 items-center gap-1.5 font-medium" title={r.fullName}>
                    {edit ? (
                      <EditText
                        value={r.name}
                        label={t("sessions.table.card")}
                        onSave={(v) => edit.card(r, "name", v)}
                        className="font-medium"
                      />
                    ) : (
                      <span className="truncate">
                        {r.name ||
                          (r.status === "done" ? (
                            <span className="text-faint">{t("status.noMatch")}</span>
                          ) : (
                            <span className="text-faint">—</span>
                          ))}
                      </span>
                    )}
                    {r.sold && <SoldChip sale={r.sold} />}
                    {r.copies != null && r.copies > 1 && (
                      <Tip
                        className="shrink-0 rounded bg-slate-100 px-1 text-2xs text-slate-600 tabular-nums dark:bg-slate-800 dark:text-slate-300"
                        text={t("sessions.table.copies", { count: r.copies })}
                      >
                        ×{r.copies}
                      </Tip>
                    )}
                  </span>
                  {r.sessionName ? (
                    // What has no column of its own is said under the name.
                    <span className="block truncate text-xs text-faint">
                      {[
                        !has("session") && r.sessionName,
                        !has("collection") && r.collection,
                        !has("location") && r.location,
                      ]
                        .filter(Boolean)
                        .join(" · ")}
                    </span>
                  ) : r.error ? (
                    <span className="block truncate text-xs text-red-600 dark:text-red-400" title={r.error}>
                      {r.error}
                    </span>
                  ) : (
                    r.idType && (
                      <span className="block text-2xs font-medium tracking-wide text-faint uppercase">{r.idType}</span>
                    )
                  )}
                </span>
                {shown.map((column) => {
                  switch (column) {
                    case "title":
                      return (
                        <ListingTitle
                          key={column}
                          listing={r.listing}
                          onSave={edit && ((v) => edit.card(r, "title", v))}
                        />
                      );
                    case "year":
                      return edit ? (
                        <EditText
                          key={column}
                          value={r.year ?? ""}
                          label={t("inventory.columns.year")}
                          onSave={(v) => edit.card(r, "year", v)}
                          className="text-slate-600 tabular-nums dark:text-slate-300"
                        />
                      ) : (
                        <span key={column} className="truncate text-slate-600 tabular-nums dark:text-slate-300">
                          {r.year || <span className="text-faint">—</span>}
                        </span>
                      );
                    case "offers":
                      return <Offers key={column} row={r} onOpen={edit && (() => edit.options(r))} />;
                    case "shipping": {
                      const own = r.plan?.shippingPolicy;
                      return (
                        <Opens key={column} onOpen={edit && (() => edit.options(r))}>
                          {own ? (
                            <span className="truncate">{edit?.policies?.get(own) ?? own}</span>
                          ) : (
                            <span className="truncate text-faint">{t("ebay.options.shipping.usual")}</span>
                          )}
                        </Opens>
                      );
                    }
                    case "category":
                      return (
                        <span
                          key={column}
                          className="min-w-0 truncate text-slate-600 dark:text-slate-300"
                          title={r.listing?.category ?? undefined}
                        >
                          {r.listing?.category ?? <span className="text-faint">—</span>}
                        </span>
                      );
                    case "specifics":
                      return <Specifics key={column} listing={r.listing} />;
                    case "condition":
                      return <ListedCondition key={column} row={r} onOpen={edit && (() => edit.options(r))} />;
                    case "listPrice":
                      return (
                        <ListPrice
                          key={column}
                          row={r}
                          onSave={
                            edit &&
                            ((v) => {
                              const asked = v ? parsePrice(v) : 0;
                              return asked == null
                                ? Promise.reject(new Error(t("inventory.columns.badPrice")))
                                : edit.listing(r, { price: asked });
                            })
                          }
                        />
                      );
                    case "listing":
                      return <EbayState key={column} listing={r.ebay} changed={r.listing?.changed} />;
                    case "set":
                      return edit ? (
                        <span key={column} className="min-w-0 text-slate-600 dark:text-slate-300">
                          <EditText
                            value={r.setName}
                            label={t("sessions.table.setNo")}
                            onSave={(v) => edit.card(r, "setName", v)}
                          />
                          <EditText
                            value={r.cardNumber}
                            shown={
                              <span className="text-xs text-faint">#{r.cardNumber || <span aria-hidden>…</span>}</span>
                            }
                            label={t("inventory.columns.number")}
                            onSave={(v) => edit.card(r, "cardNumber", v.replace(/^#\s*/, ""))}
                          />
                        </span>
                      ) : (
                        <span key={column} className="min-w-0 text-slate-600 dark:text-slate-300">
                          <span className="block truncate" title={r.setName}>
                            {r.setName || "—"}
                          </span>
                          {r.cardNumber && <span className="block truncate text-xs text-faint">#{r.cardNumber}</span>}
                        </span>
                      );
                    case "collection":
                      return (
                        <span key={column} className="flex min-w-0">
                          {r.collection ? (
                            <CollectionBadge
                              name={r.collection}
                              color={collectionColors?.get(r.collectionId ?? NO_GROUP)}
                            />
                          ) : (
                            <span className="text-faint">—</span>
                          )}
                        </span>
                      );
                    case "location": {
                      const color = r.location && locationColors?.get(r.locationId ?? NO_GROUP);
                      return color ? (
                        <span key={column} className="flex min-w-0">
                          <CollectionBadge name={r.location ?? ""} color={color} />
                        </span>
                      ) : (
                        <span
                          key={column}
                          className="min-w-0 truncate text-slate-600 dark:text-slate-300"
                          title={r.location}
                        >
                          {r.location || <span className="text-faint">—</span>}
                        </span>
                      );
                    }
                    case "session":
                      return (
                        <span
                          key={column}
                          className="min-w-0 truncate text-slate-600 dark:text-slate-300"
                          title={r.sessionName}
                        >
                          {r.sessionName || <span className="text-faint">—</span>}
                        </span>
                      );
                    case "match":
                      return (
                        <span key={column} className="flex items-center gap-1.5">
                          {r.edited ? (
                            <EditedChip />
                          ) : r.picked ? (
                            <PickedChip />
                          ) : (
                            <ConfidenceChip value={r.confidence} />
                          )}
                          {r.toReview && <ReviewMark />}
                          {r.byAgent ? <AgentMark note={r.reviewNote} /> : r.accepted && <AcceptedMark />}
                        </span>
                      );
                    case "price":
                      return (
                        <span key={column} className="text-right tabular-nums">
                          {price(r.price, r.priceCurrency)}
                        </span>
                      );
                    case "ebay":
                      return <MarketCell key={column} range={r.marketRange} />;
                    case "grade":
                      return (
                        <span key={column} className="text-right tabular-nums" title={r.condition ?? undefined}>
                          {r.grade != null ? (
                            grade(r.grade)
                          ) : r.condition ? (
                            <span className="text-xs">{r.condition}</span>
                          ) : (
                            "—"
                          )}
                        </span>
                      );
                    case "slab":
                      return <SlabCell key={column} slab={r.slab} />;
                    case "sold":
                      return (
                        <span key={column} className="text-right tabular-nums" title={r.sold?.via || undefined}>
                          {r.sold ? (
                            <>
                              <span className="block">{price(r.sold.price, r.sold.currency)}</span>
                              <span className="block text-xs text-faint">{day(r.sold.at)}</span>
                            </>
                          ) : (
                            <span className="text-faint">—</span>
                          )}
                        </span>
                      );
                    case "status":
                      return (
                        <span key={column} className="flex items-center gap-1.5">
                          {r.status && <StatusChip status={r.status} stage={r.stage} cropping={cropping} />}
                          {r.synced && (
                            <Cloud className="h-3.5 w-3.5 text-icon" aria-label={t("sessions.table.synced")} />
                          )}
                          <EbayBadge listing={r.ebay} />
                        </span>
                      );
                  }
                })}
              </div>
            );
          })}
        </div>
      </div>
    </div>
  );
}

function Header({
  k,
  sort,
  onSort,
  right,
  children,
}: {
  k: SortKey;
  sort?: Sort | null;
  onSort?: (key: SortKey) => void;
  right?: boolean;
  children: ReactNode;
}) {
  const t = useT();
  if (!onSort) return <span className={clsx(right && "text-right")}>{children}</span>;
  const active = sort?.key === k;
  const Arrow = sort?.desc ? ArrowDown : ArrowUp;
  return (
    <button
      className={clsx(
        "flex items-center gap-0.5 uppercase hover:text-slate-800 dark:hover:text-slate-200",
        right && "justify-end",
        active && "text-slate-800 dark:text-slate-200",
      )}
      onClick={() => onSort(k)}
      title={t("sessions.table.sort")}
    >
      {children}
      {active && <Arrow className="h-3 w-3" />}
    </button>
  );
}

/** What an editable cell looks like under the pointer: a field to type in. */
const EDITABLE =
  "-mx-1 min-w-0 cursor-text rounded px-1 text-left hover:bg-white hover:ring-1 hover:ring-slate-300 dark:hover:bg-slate-950 dark:hover:ring-slate-700";

/** A cell's text that is typed over in place: a click opens it, Enter or leaving it saves, Escape doesn't. */
function EditText({
  value,
  shown,
  label,
  onSave,
  className,
  right,
  counted,
  clamp,
}: {
  value: string;
  /** What the cell shows while it isn't typed in, where that isn't the value itself. */
  shown?: ReactNode;
  label: string;
  onSave: (value: string) => Promise<unknown>;
  className?: string;
  right?: boolean;
  /** A listing title: its length is counted while it is typed. */
  counted?: boolean;
  /** Shown on two lines instead of cut on one. */
  clamp?: boolean;
}) {
  const t = useT();
  const [draft, setDraft] = useState<string | null>(null);
  const [saving, setSaving] = useState(false);
  if (draft === null)
    return (
      <button
        type="button"
        className={clsx(
          EDITABLE,
          "max-w-full",
          clamp ? "line-clamp-2" : "block truncate",
          right && "ml-auto",
          className,
        )}
        onClick={(e) => {
          e.stopPropagation();
          setDraft(value);
        }}
        title={`${label}: ${t("inventory.columns.editHint")}`}
      >
        {shown ?? (value || <span className="text-faint">—</span>)}
      </button>
    );
  const commit = () => {
    const next = draft.trim().replace(/\s+/g, " ");
    if (next === value.trim()) return setDraft(null);
    setSaving(true);
    onSave(next)
      .then(() => setDraft(null))
      .catch(toastError)
      .finally(() => setSaving(false));
  };
  return (
    <span className="flex min-w-0 items-center gap-1.5" onClick={(e) => e.stopPropagation()}>
      <input
        autoFocus
        className={clsx("input min-w-0 flex-1 px-1.5 py-0.5 text-sm", right && "text-right tabular-nums")}
        value={draft}
        disabled={saving}
        onChange={(e) => setDraft(e.target.value)}
        onFocus={(e) => e.target.select()}
        onBlur={commit}
        onKeyDown={(e) => {
          e.stopPropagation();
          if (e.key === "Enter") commit();
          else if (e.key === "Escape") setDraft(null);
        }}
        aria-label={label}
      />
      {counted && <TitleCount text={draft} />}
    </span>
  );
}

/** A cell that opens the row's listing options instead of the card. */
function Opens({ onOpen, children }: { onOpen?: () => void; children: ReactNode }) {
  const t = useT();
  if (!onOpen) return <span className="flex min-w-0 text-slate-600 dark:text-slate-300">{children}</span>;
  return (
    <button
      type="button"
      className={clsx(EDITABLE, "flex max-w-full cursor-pointer text-slate-600 dark:text-slate-300")}
      onClick={(e) => {
        e.stopPropagation();
        onOpen();
      }}
      title={t("ebay.options.open")}
    >
      {children}
    </button>
  );
}

/** The card's eBay listing title, whole, with its length against what a listing takes. */
function ListingTitle({ listing, onSave }: { listing?: EbayPreview; onSave?: (title: string) => Promise<unknown> }) {
  const t = useT();
  if (!listing) return <span className="text-faint">—</span>;
  if (listing.problem)
    return (
      <span className="min-w-0 truncate text-xs text-red-600 dark:text-red-400" title={listing.problem}>
        {listing.problem}
      </span>
    );
  if (onSave)
    return (
      <span className="flex min-w-0 items-center gap-2">
        <span className="min-w-0 flex-1">
          <EditText
            value={listing.title}
            label={t("inventory.columns.listingTitle")}
            onSave={onSave}
            className="leading-snug"
            counted
            clamp
          />
        </span>
        {listing.customTitle && <CustomTitleMark />}
        <TitleCount text={listing.title} />
      </span>
    );
  return (
    <span className="flex min-w-0 items-center gap-2">
      <span
        className="line-clamp-2 min-w-0 flex-1 leading-snug"
        title={[listing.title, leftOutText(listing.leftOut)].filter(Boolean).join("\n")}
      >
        {listing.title}
      </span>
      {listing.customTitle && <CustomTitleMark />}
      <TitleCount text={listing.title} />
    </span>
  );
}

/** The condition the card is listed in: a slab's grade, or the one chosen for an ungraded card. */
function ListedCondition({ row, onOpen }: { row: Row; onOpen?: () => void }) {
  const listing = row.listing;
  if (!listing?.condition) return <span className="text-faint">—</span>;
  if (listing.ungraded == null)
    return (
      <span className="min-w-0 truncate text-slate-600 dark:text-slate-300" title={listing.condition}>
        {listing.condition}
      </span>
    );
  const chosen = conditions().find((c) => c.value === (listing.ungraded || "near_mint"));
  return (
    <Opens onOpen={onOpen}>
      <span className="min-w-0">
        <span className={clsx("block truncate", !listing.ungraded && "text-faint")}>{chosen?.label}</span>
        {row.plan?.conditionNote && (
          <span className="block truncate text-xs text-faint" title={row.plan.conditionNote}>
            {row.plan.conditionNote}
          </span>
        )}
      </span>
    </Opens>
  );
}

/** Whether buyers can make offers, and what is answered at once. */
function Offers({ row, onOpen }: { row: Row; onOpen?: () => void }) {
  const t = useT();
  const plan = row.plan;
  if (!plan?.bestOffer)
    return (
      <Opens onOpen={onOpen}>
        <span className="text-faint">{t("ebay.options.offers.off")}</span>
      </Opens>
    );
  const at = listPrice(row);
  const amount = (percent?: number | null) =>
    percent && at ? price(Math.round(at.value * percent) / 100, at.currency) : null;
  const [accept, decline] = [amount(plan.acceptPercent), amount(plan.declinePercent)];
  return (
    <Opens onOpen={onOpen}>
      <Tip
        className="min-w-0"
        text={[
          accept && t("ebay.options.offers.accepts", { percent: plan.acceptPercent ?? 0, amount: accept }),
          decline && t("ebay.options.offers.declines", { percent: plan.declinePercent ?? 0, amount: decline }),
          !(accept && decline) && t("ebay.options.offers.asks"),
        ]
          .filter(Boolean)
          .join("\n")}
      >
        <span className="block truncate">{t("ebay.options.offers.on")}</span>
        {(accept || decline) && (
          <span className="block truncate text-xs text-faint tabular-nums">
            {[accept && `≥ ${accept}`, decline && `< ${decline}`].filter(Boolean).join(" · ")}
          </span>
        )}
      </Tip>
    </Opens>
  );
}

/** A listing's item specifics on two lines; all of them, one a line, on hover. */
function Specifics({ listing }: { listing?: EbayPreview }) {
  if (!listing?.specifics.length) return <span className="text-faint">—</span>;
  return (
    <Tip
      className="line-clamp-2 min-w-0 text-xs leading-snug text-slate-600 dark:text-slate-300"
      text={listing.specifics.map((s) => `${s.name}: ${s.value}`).join("\n")}
    >
      {listing.specifics.map((s) => s.value).join(" · ")}
    </Tip>
  );
}

/** The price the card is listed at; fainter while it is only where its listing would start. */
function ListPrice({ row, onSave }: { row: Row; onSave?: (price: string) => Promise<unknown> }) {
  const t = useT();
  const at = listPrice(row);
  // The user's own price, or the one eBay has: not just where the listing would start.
  const set = !!row.ebay?.status || row.plan?.price != null;
  if (onSave && row.listing && !row.listing.problem)
    return (
      <EditText
        value={at ? at.value.toFixed(2) : ""}
        shown={
          at ? (
            <span className={clsx("tabular-nums", !set && "text-faint")}>{price(at.value, at.currency)}</span>
          ) : undefined
        }
        label={`${t("inventory.columns.listPrice")} (${row.listing.currency})`}
        onSave={onSave}
        right
      />
    );
  if (!at) return <span className="text-right text-faint">—</span>;
  if (set) return <span className="text-right tabular-nums">{price(at.value, at.currency)}</span>;
  return (
    <Tip className="text-right text-faint tabular-nums" text={t("inventory.columns.listPriceHint")}>
      {price(at.value, at.currency)}
    </Tip>
  );
}

function SlabCell({ slab }: { slab?: SlabLabel | null }) {
  const t = useT();
  if (!slab) return <span className="pl-2 text-faint">—</span>;
  return (
    <span
      className="min-w-0 pl-2"
      title={[
        slab.company,
        slab.grade,
        slab.certificate && t("sessions.table.certificate", { number: slab.certificate }),
      ]
        .filter(Boolean)
        .join(" · ")}
    >
      <span className="block truncate font-medium">{slab.company || t("sessions.table.slab")}</span>
      {slab.grade && <span className="block truncate text-xs text-faint tabular-nums">{slab.grade}</span>}
    </span>
  );
}

function Thumb({ src }: { src?: string }) {
  if (!src)
    return (
      <span className="flex h-11 w-8 items-center justify-center rounded bg-slate-100 dark:bg-slate-800">
        <ImageOff className="h-3.5 w-3.5 text-icon" />
      </span>
    );
  return <img src={src} alt="" loading="lazy" className="h-11 w-auto max-w-[40px] rounded object-contain shadow-xs" />;
}

/** Min–max of a card's active eBay listings, with the median and their count on hover. */
function MarketCell({ range }: { range?: PriceRange | null }) {
  const t = useT();
  if (!range) return <span className="text-right text-faint">—</span>;
  return (
    <Tip
      className="text-right text-xs whitespace-nowrap tabular-nums"
      text={t("sessions.table.ebayRangeTitle", {
        count: range.count,
        average: price(range.average, range.currency),
        median: price(range.median, range.currency),
      })}
    >
      {range.min === range.max
        ? shortPrice(range.min, range.currency)
        : `${shortPrice(range.min, range.currency)}–${shortPrice(range.max, range.currency)}`}
    </Tip>
  );
}
