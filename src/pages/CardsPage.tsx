// Every identified card of every local session: search, filter, totals, where cards are kept, the collection
// they are in, whether they sold, and how many of each there are.

import clsx from "clsx";
import {
  Bookmark,
  BookmarkPlus,
  Bot,
  CircleQuestionMark,
  Check,
  Columns3,
  ExternalLink,
  Folder,
  MapPin,
  Pencil,
  RotateCw,
  Search,
  Tag,
  Trash2,
  Undo2,
  X,
} from "lucide-react";
import { useEffect, useMemo, useRef, useState, type ReactNode } from "react";
import { Link, useLocation } from "react-router-dom";
import BulkEditDialog from "../components/BulkEditDialog";
import DetailPanel from "../components/DetailPanel";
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
import Menu from "../components/Menu";
import Modal, { ErrorNote } from "../components/Modal";
import Select, { type SelectOption } from "../components/Select";
import SessionTable from "../components/SessionTable";
import { toast, toastError, turnUpright } from "../components/Toast";
import {
  api,
  errorText,
  NO_GROUP,
  onItemUpdated,
  type CardFilter,
  type CardGroup,
  type CardQuery,
  type CardSearch,
  type ItemDetail,
  type ItemSummary,
  type SavedView,
  type Stock,
} from "../lib/api";
import { CARD_COLUMNS, cardColumnLabel, cardColumns, USUAL_CARD_COLUMNS, type CardColumn } from "../lib/cardColumns";
import { rowFromItem, sortRows, viewFromItem, type Sort, type SortKey } from "../lib/cardview";
import { rich, useT } from "../i18n";
import { amounts } from "../lib/format";
import { SEARCH_FIELD } from "../lib/shortcuts";

const FILTERS: CardFilter[] = ["all", "review", "graded", "duplicates", "agent"];
const STOCKS: Stock[] = ["in_stock", "listed", "unlisted", "sold", "to_pick", "all"];
/** How many cards one search brings; "Show more" brings the next ones. */
const PAGE = 1000;
/** The Select value for "any collection" or "any location": no name is it. */
const ANY = "\u0000";
/** The page as it opens: the cards in stock. */
const START: CardQuery = { text: "", filter: "all", stock: "in_stock", collectionId: null, locationId: null };

const sameQuery = (a: CardQuery, b: CardQuery) =>
  a.text.trim() === b.text.trim() &&
  a.filter === b.filter &&
  a.stock === b.stock &&
  a.collectionId === b.collectionId &&
  a.locationId === b.locationId;

/** A saved view's search, whatever wrote it. */
const queryOf = (v: SavedView): CardQuery => ({
  text: v.text ?? "",
  filter: v.filter || "all",
  stock: v.stock || "all",
  collectionId: v.collectionId ?? null,
  locationId: v.locationId ?? null,
});

export default function CardsPage() {
  const t = useT();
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
  /** The table's columns, as the settings keep them, and whether they are being chosen. */
  const [columns, setColumns] = useState<CardColumn[]>(USUAL_CARD_COLUMNS);
  const [choosing, setChoosing] = useState(false);
  const [savingView, setSavingView] = useState(false);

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
        setColumns(cardColumns(s.cardColumns));
      })
      .catch(() => {});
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
  useEffect(() => {
    selectedRef.current = selected;
  }, [selected]);

  // Edits, picks and accepts from here or elsewhere: patch the card, keep its session and copies; read the open
  // card again, so the panel (and what its buttons do) follows.
  useEffect(() => {
    const un = onItemUpdated((item) => {
      setResult((r) => r && { ...r, cards: r.cards.map((c) => (c.id === item.id ? { ...c, ...item } : c)) });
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
  const rows = useMemo(
    () =>
      sortRows(
        cards.map((c) => ({ ...rowFromItem(c), sessionName: c.sessionName, copies: c.copies })),
        sort,
      ),
    [cards, sort],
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
      badge: <span className="text-xs text-slate-400 tabular-nums">{g.cards}</span>,
    })),
  ];
  // The view shown, when the search is one that was saved.
  const view = views.find((v) => sameQuery(queryOf(v), query));
  const storeViews = (next: SavedView[]) => api.saveCardViews(next).then(setViews);

  const onSort = (key: SortKey) =>
    setSort((s) =>
      s?.key !== key ? { key, desc: key === "price" || key === "grade" } : s.desc ? null : { key, desc: true },
    );

  return (
    <div className="flex h-full">
      <div className="flex min-w-0 flex-1 flex-col">
        <header className="border-b border-slate-200 px-6 pt-4 pb-3 dark:border-slate-800">
          <div className="flex items-center gap-3">
            <h1 className="flex-1 text-lg font-semibold">{t("cards.title")}</h1>
            {result && (
              <span className="text-sm text-slate-500">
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
          <p className="mt-0.5 text-xs text-slate-500">{t("cards.intro")}</p>
        </header>

        {checkedRows.length > 0 ? (
          <div className="flex flex-wrap items-center gap-2 border-b border-slate-200 bg-accent/5 px-4 py-2 text-sm dark:border-slate-800 dark:bg-accent/10">
            <span className="font-medium">{t("cards.selected", { count: checkedRows.length })}</span>
            <span className="flex-1" />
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
              <button className="btn px-2 py-1 text-xs" onClick={() => setSelling(checkedCards.filter((c) => !c.sold))}>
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
              {FILTERS.map((key) => (
                <Chip key={key} on={query.filter === key} onClick={() => search({ filter: key })}>
                  {key === "review" && <CircleQuestionMark className="h-3.5 w-3.5" />}
                  {key === "agent" && <Bot className="h-3.5 w-3.5" />}
                  {t(`cards.filter.${key}`)}
                </Chip>
              ))}
              <span className="flex-1" />
              <label className="relative">
                <Search className="pointer-events-none absolute top-1/2 left-2 h-3.5 w-3.5 -translate-y-1/2 text-slate-400" />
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
                options={STOCKS.map((value) => ({ value, label: t(`inventory.stock.${value}`) }))}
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
                  ...views.map((v) => ({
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
          <p className="flex items-center gap-3 border-b border-slate-200 bg-slate-50 px-4 py-1.5 text-xs text-slate-500 dark:border-slate-800 dark:bg-slate-900">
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
            />
          ) : (
            result && (
              <div className="flex h-full flex-col items-center justify-center gap-2 text-sm text-slate-500">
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
          extra={
            <>
              <CardStock card={detail} collections={inventory?.collections ?? []} />
              <Link
                to={`/sessions/${detail.sessionId}`}
                className="flex items-center gap-1 text-xs font-medium text-accent hover:underline"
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
          onClose={() => setChoosing(false)}
          onSave={(next) => api.saveCardColumns(next).then((kept) => setColumns(cardColumns(kept)))}
        />
      )}
      {savingView && (
        <LabelDialog
          title={t("inventory.views.saveTitle")}
          hint={t("inventory.views.saveHint")}
          confirm={t("common.save")}
          onClose={() => setSavingView(false)}
          onSave={(name) =>
            storeViews([...views, { ...query, id: "", name }]).then(() => toast(t("inventory.views.saved", { name })))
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
  onClose,
  onSave,
}: {
  shown: CardColumn[];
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
  const usual = CARD_COLUMNS.every((c) => chosen.has(c) === USUAL_CARD_COLUMNS.includes(c));
  return (
    <Modal
      title={t("inventory.columns.title")}
      width="max-w-sm"
      onClose={onClose}
      footer={
        <>
          <button className="btn mr-auto" onClick={() => setChosen(new Set(USUAL_CARD_COLUMNS))} disabled={usual}>
            {t("inventory.columns.reset")}
          </button>
          <button className="btn" onClick={onClose}>
            {t("common.cancel")}
          </button>
          <button
            className="btn btn-primary"
            // The usual ones are stored as no choice, so a later version's usual columns reach this user too.
            onClick={() => save(usual ? null : CARD_COLUMNS.filter((c) => chosen.has(c)))}
          >
            {t("common.save")}
          </button>
        </>
      }
    >
      <p className="mb-3 text-xs text-slate-500">{t("inventory.columns.hint")}</p>
      <ul className="space-y-1">
        {CARD_COLUMNS.map((column) => (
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
              {cardColumnLabel(column)}
            </label>
          </li>
        ))}
      </ul>
      <ErrorNote>{error}</ErrorNote>
    </Modal>
  );
}
