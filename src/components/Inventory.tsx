// What the Cards page, a session and the pick list share of the inventory: the collections and locations in use,
// the dialogs that name them or mark cards sold, and a card's own stock in its panel.

import { Check, Folder, PackageCheck, Pencil, Tag, Undo2 } from "lucide-react";
import { useCallback, useEffect, useState, type ReactNode } from "react";
import { useT } from "../i18n";
import {
  api,
  errorText,
  onItemUpdated,
  onSessionDeleted,
  NO_GROUP,
  type CardGroup,
  type GroupKind,
  type Inventory,
  type ItemSummary,
  type Sale,
  type SaleInput,
} from "../lib/api";
import { day, parseAmount, price, today } from "../lib/format";
import Modal, { ErrorNote } from "./Modal";
import { toast, toastError } from "./Toast";
import Tip from "./Tip";

/** The collections and locations in use and how many sold cards wait to be pulled, read again (a moment after)
 * whenever a card changes, and at once with `refresh`. */
export function useInventory(): [Inventory | null, () => void] {
  const [inventory, setInventory] = useState<Inventory | null>(null);
  const [asked, setAsked] = useState(0);
  const refresh = useCallback(() => setAsked((n) => n + 1), []);
  useEffect(() => {
    let live = true;
    api
      .getInventory()
      .then((i) => live && setInventory(i))
      .catch(() => {});
    return () => {
      live = false;
    };
  }, [asked]);
  useEffect(() => {
    // A running session changes cards many times a second: one read once they pause. A deleted session takes
    // its cards with it without a word about each.
    let timer: ReturnType<typeof setTimeout> | undefined;
    const soon = () => {
      clearTimeout(timer);
      timer = setTimeout(refresh, 500);
    };
    const un = [onItemUpdated(soon), onSessionDeleted(soon)];
    return () => {
      clearTimeout(timer);
      for (const off of un) void off.then((f) => f());
    };
  }, [refresh]);
  return [inventory, refresh];
}

/** A name to choose, in its badge's colour when it has one: a collection, a box, a place cards sell at. */
type Named = Pick<CardGroup, "name" | "color">;

/** Names already in use, to take over with a click instead of typing them again. A collection is in the colour
 * of its badge. */
export function Suggestions({
  names,
  value,
  onPick,
}: {
  names: Named[];
  value: string;
  onPick: (name: string) => void;
}) {
  const shown = names.filter((n) => n.name.toLowerCase() !== value.trim().toLowerCase()).slice(0, 12);
  if (shown.length === 0) return null;
  return (
    <div className="flex flex-wrap gap-1.5">
      {shown.map((n) => (
        <button
          key={n.name}
          type="button"
          className={
            n.color && known(n.color) !== "gray"
              ? `rounded-full px-2.5 py-0.5 text-xs font-medium hover:brightness-95 dark:hover:brightness-125 ${BADGE[known(n.color)]}`
              : "rounded-full bg-slate-100 px-2.5 py-0.5 text-xs font-medium text-slate-600 hover:bg-slate-200 dark:bg-slate-800 dark:text-slate-300 dark:hover:bg-slate-700"
          }
          onClick={() => onPick(n.name)}
        >
          {n.name}
        </button>
      ))}
    </div>
  );
}

/** Asks for a name (a collection, a location, a view) with those in use to choose from. `clear` is a second
 * action that saves no name at all. */
export function LabelDialog({
  title,
  initial = "",
  hint,
  placeholder,
  confirm,
  clear,
  suggestions = [],
  onClose,
  onSave,
}: {
  title: string;
  initial?: string;
  hint?: string;
  placeholder?: string;
  confirm: string;
  clear?: string;
  suggestions?: Named[];
  onClose: () => void;
  onSave: (name: string) => Promise<unknown>;
}) {
  const t = useT();
  const [name, setName] = useState(initial);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const save = (value: string) => {
    setBusy(true);
    setError(null);
    onSave(value.trim())
      .then(onClose)
      .catch((e) => {
        setError(errorText(e));
        setBusy(false);
      });
  };
  return (
    <Modal
      title={title}
      width="max-w-md"
      onClose={onClose}
      footer={
        <>
          {clear && (
            <button className="btn mr-auto" onClick={() => save("")} disabled={busy}>
              {clear}
            </button>
          )}
          <button className="btn" onClick={onClose}>
            {t("common.cancel")}
          </button>
          <button className="btn btn-primary" onClick={() => save(name)} disabled={busy || !name.trim()}>
            {confirm}
          </button>
        </>
      }
    >
      <form
        className="space-y-3"
        onSubmit={(e) => {
          e.preventDefault();
          if (name.trim()) save(name);
        }}
      >
        <input
          className="input"
          value={name}
          maxLength={80}
          placeholder={placeholder}
          onChange={(e) => setName(e.target.value)}
          autoFocus
          onFocus={(e) => e.target.select()}
        />
        <Suggestions names={suggestions} value={name} onPick={setName} />
        {hint && <p className="text-xs text-faint">{hint}</p>}
        <ErrorNote>{error}</ErrorNote>
      </form>
    </Modal>
  );
}

/** Moves cards into a collection: one in use, or a new one by its name. */
export function CollectionDialog({
  itemIds,
  collections,
  onClose,
  onDone,
}: {
  itemIds: number[];
  collections: CardGroup[];
  onClose: () => void;
  onDone?: () => void;
}) {
  const t = useT();
  return (
    <LabelDialog
      title={t("inventory.collection.title", { count: itemIds.length })}
      hint={t("inventory.collection.hint")}
      placeholder={t("inventory.collection.placeholder")}
      confirm={t("inventory.collection.confirm")}
      clear={t("inventory.collection.remove")}
      suggestions={collections}
      onClose={onClose}
      onSave={(collection) =>
        groupByName("collection", itemIds, collection).then((n) => {
          onDone?.();
          toast(
            collection
              ? t("inventory.collection.moved", { count: n, collection })
              : t("inventory.collection.removed", { count: n }),
          );
        })
      }
    />
  );
}

/** Marks cards sold: where, for how much, when, and whether they still have to be pulled from their boxes. */
export function SoldDialog({
  cards,
  onClose,
  onDone,
}: {
  cards: ItemSummary[];
  onClose: () => void;
  onDone?: () => void;
}) {
  const t = useT();
  const one = cards.length === 1 ? cards[0] : null;
  const [via, setVia] = useState("");
  const [amount, setAmount] = useState(one?.price != null ? String(one.price) : "");
  const [currency, setCurrency] = useState(cards[0]?.priceCurrency || "USD");
  const [date, setDate] = useState(today());
  const [toPick, setToPick] = useState(true);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const typed = amount.trim() ? parseAmount(amount) : null;
  const badPrice = amount.trim() !== "" && (typed == null || typed < 0);
  const places: Named[] = [
    "eBay",
    "Whatnot",
    "TCGplayer",
    t("inventory.sold.places.show"),
    t("inventory.sold.places.person"),
  ].map((name) => ({ name }));
  const submit = () => {
    const sale: SaleInput = {
      price: typed,
      currency: typed == null ? "" : currency.trim(),
      via,
      at: date || null,
      toPick,
    };
    setBusy(true);
    setError(null);
    api
      .sellItems(
        cards.map((c) => c.id),
        sale,
      )
      .then((r) => {
        onDone?.();
        const lines = [t("inventory.sold.done", { count: r.sold })];
        if (r.ending > 0) lines.push(t("inventory.sold.ending", { count: r.ending }));
        if (r.stillListed > 0) lines.push(t("inventory.sold.stillListed", { count: r.stillListed }));
        toast(lines.join(" · "));
        onClose();
      })
      .catch((e) => {
        setError(errorText(e));
        setBusy(false);
      });
  };
  return (
    <Modal
      title={t("inventory.sold.title", { count: cards.length })}
      width="max-w-md"
      onClose={onClose}
      footer={
        <>
          <button className="btn" onClick={onClose}>
            {t("common.cancel")}
          </button>
          <button className="btn btn-primary" onClick={submit} disabled={busy || badPrice}>
            {t("inventory.sold.confirm")}
          </button>
        </>
      }
    >
      <form
        className="space-y-4"
        onSubmit={(e) => {
          e.preventDefault();
          if (!badPrice) submit();
        }}
      >
        <div className="space-y-2">
          <label className="label" htmlFor="sold-via">
            {t("inventory.sold.via")}
          </label>
          <input
            id="sold-via"
            className="input"
            value={via}
            maxLength={80}
            placeholder={t("inventory.sold.viaPlaceholder")}
            onChange={(e) => setVia(e.target.value)}
            autoFocus
          />
          <Suggestions names={places} value={via} onPick={setVia} />
        </div>
        <div className="grid grid-cols-[1fr_5rem_1fr] gap-3">
          <div>
            <label className="label" htmlFor="sold-price">
              {t("inventory.sold.price")}
            </label>
            <input
              id="sold-price"
              className="input"
              inputMode="decimal"
              value={amount}
              onChange={(e) => setAmount(e.target.value)}
              aria-invalid={badPrice}
            />
          </div>
          <div>
            <label className="label" htmlFor="sold-currency">
              {t("inventory.sold.currency")}
            </label>
            <input
              id="sold-currency"
              className="input uppercase"
              value={currency}
              maxLength={3}
              disabled={typed == null}
              onChange={(e) => setCurrency(e.target.value.toUpperCase())}
            />
          </div>
          <div>
            <label className="label" htmlFor="sold-date">
              {t("inventory.sold.date")}
            </label>
            <input
              id="sold-date"
              type="date"
              className="input"
              value={date}
              max={today()}
              onChange={(e) => setDate(e.target.value)}
            />
          </div>
          {!one && <p className="col-span-3 -mt-1 text-xs text-faint">{t("inventory.sold.priceHint")}</p>}
        </div>
        <label className="flex items-start gap-2 text-sm">
          <input
            type="checkbox"
            className="mt-0.5 h-4 w-4 accent-[var(--color-accent)]"
            checked={toPick}
            onChange={(e) => setToPick(e.target.checked)}
          />
          <span>
            {t("inventory.sold.toPull")}
            <span className="block text-xs text-faint">{t("inventory.sold.toPullHint")}</span>
          </span>
        </label>
        <ErrorNote>{error}</ErrorNote>
      </form>
    </Modal>
  );
}

/** What a sale says in one line: where, for how much, when. */
export function saleText(t: ReturnType<typeof useT>, sale: Sale): string {
  const vars = { via: sale.via, price: price(sale.price, sale.currency), date: day(sale.at) };
  return sale.via ? t("inventory.sold.noteVia", vars) : t("inventory.sold.note", vars);
}

/** A sold card's mark in a table row: amber while the card still has to be pulled. One short word, as the
 * card's name shares the cell. */
export function SoldChip({ sale }: { sale: Sale }) {
  const t = useT();
  return (
    <Tip
      className={
        sale.picked
          ? "shrink-0 rounded bg-slate-200 px-1 text-2xs font-medium text-slate-600 dark:bg-slate-700 dark:text-slate-300"
          : "shrink-0 rounded bg-amber-100 px-1 text-2xs font-medium text-amber-800 dark:bg-amber-900/50 dark:text-amber-200"
      }
      text={`${saleText(t, sale)} · ${sale.picked ? t("inventory.sold.pulled") : t("inventory.sold.waiting")}`}
    >
      {t("inventory.sold.chip")}
    </Tip>
  );
}

/** A card's stock in its panel: its collection, and its sale or the button that marks it sold. */
export function CardStock({ card, collections }: { card: ItemSummary; collections: CardGroup[] }) {
  const t = useT();
  const [dialog, setDialog] = useState<"collection" | "sold" | null>(null);
  const sale = card.sold;
  const button = (label: string, icon: ReactNode, onClick: () => void) => (
    <button className="btn px-2 py-1 text-xs" onClick={onClick}>
      {icon} {label}
    </button>
  );
  return (
    <div className="space-y-2 rounded-md border border-slate-200 px-3 py-2 text-sm dark:border-slate-800">
      <div className="flex items-center gap-2">
        <Folder className="h-3.5 w-3.5 shrink-0 text-icon" />
        <span className="flex min-w-0 flex-1">
          {card.collection ? (
            <CollectionBadge name={card.collection} color={colorsOf(collections).get(card.collectionId ?? NO_GROUP)} />
          ) : (
            <span className="truncate text-faint">{t("inventory.collection.none")}</span>
          )}
        </span>
        {button(t("inventory.collection.set"), <Pencil className="h-3.5 w-3.5" />, () => setDialog("collection"))}
        {!sale && button(t("inventory.sold.mark"), <Tag className="h-3.5 w-3.5" />, () => setDialog("sold"))}
      </div>
      {sale && (
        <>
          <div className="flex items-start gap-2">
            <PackageCheck className="mt-0.5 h-3.5 w-3.5 shrink-0 text-icon" />
            <span className="min-w-0 flex-1">
              {saleText(t, sale)}
              <span className="block text-xs text-faint">
                {sale.picked ? t("inventory.sold.pulled") : t("inventory.sold.waiting")}
              </span>
            </span>
          </div>
          <div className="flex flex-wrap justify-end gap-2">
            {!sale.picked &&
              button(
                t("inventory.sold.markPulled"),
                <Check className="h-3.5 w-3.5" />,
                () => void api.pickItems([card.id]).catch(toastError),
              )}
            {button(
              t("inventory.sold.restock"),
              <Undo2 className="h-3.5 w-3.5" />,
              () =>
                void api
                  .restockItems([card.id])
                  .then((n) => toast(t("inventory.sold.restocked", { count: n })))
                  .catch(toastError),
            )}
          </div>
        </>
      )}
      {dialog === "collection" && (
        <CollectionDialog itemIds={[card.id]} collections={collections} onClose={() => setDialog(null)} />
      )}
      {dialog === "sold" && <SoldDialog cards={[card]} onClose={() => setDialog(null)} />}
    </div>
  );
}

/** The colours a collection's badge can have (`COLLECTION_COLORS` in Rust); the first is the plain one. */
export const COLLECTION_COLORS = ["gray", "red", "orange", "amber", "green", "teal", "blue", "violet", "pink"] as const;
type BadgeColor = (typeof COLLECTION_COLORS)[number];

// Whole class names: Tailwind finds them only written out.
const BADGE: Record<BadgeColor, string> = {
  gray: "bg-slate-100 text-slate-700 dark:bg-slate-800 dark:text-slate-200",
  red: "bg-red-100 text-red-800 dark:bg-red-900/50 dark:text-red-200",
  orange: "bg-orange-100 text-orange-800 dark:bg-orange-900/50 dark:text-orange-200",
  amber: "bg-amber-100 text-amber-800 dark:bg-amber-900/50 dark:text-amber-200",
  green: "bg-emerald-100 text-emerald-800 dark:bg-emerald-900/50 dark:text-emerald-200",
  teal: "bg-teal-100 text-teal-800 dark:bg-teal-900/50 dark:text-teal-200",
  blue: "bg-blue-100 text-blue-800 dark:bg-blue-900/50 dark:text-blue-200",
  violet: "bg-violet-100 text-violet-800 dark:bg-violet-900/50 dark:text-violet-200",
  pink: "bg-pink-100 text-pink-800 dark:bg-pink-900/50 dark:text-pink-200",
};
const DOT: Record<BadgeColor, string> = {
  gray: "bg-slate-400",
  red: "bg-red-500",
  orange: "bg-orange-500",
  amber: "bg-amber-500",
  green: "bg-emerald-500",
  teal: "bg-teal-500",
  blue: "bg-blue-500",
  violet: "bg-violet-500",
  pink: "bg-pink-500",
};
/** A stored colour as one this version knows: none, or one of a newer version, is the plain one. */
const known = (color?: string): BadgeColor =>
  (COLLECTION_COLORS as readonly string[]).includes(color ?? "") ? (color as BadgeColor) : "gray";

/** The collections' (or the boxes') colours by their ids, as a table row looks its own up. */
export function colorsOf(collections: CardGroup[] | undefined): Map<number, string> {
  return new Map((collections ?? []).map((c) => [c.id, c.color ?? ""]));
}

/** The id of the collection or box someone typed the name of: the one of that name, else a new one; none for
 * no name. */
export const groupNamed = async (kind: GroupKind, name: string): Promise<number | null> =>
  name.trim() ? (await api.createGroup(kind, name)).id : null;

/** Puts the cards into the collection or box of that name (no name = out of any); answers how many changed. */
export const groupByName = async (kind: GroupKind, itemIds: number[], name: string): Promise<number> =>
  api.groupItems(kind, itemIds, await groupNamed(kind, name));

/** A collection's or a box's name in its colour. */
export function CollectionBadge({ name, color }: { name: string; color?: string }) {
  return (
    <span className={`min-w-0 truncate rounded px-1.5 py-0.5 text-xs font-medium ${BADGE[known(color)]}`} title={name}>
      {name}
    </span>
  );
}

/** A collection's colour as a dot, for lists that have no room for the badge. */
export function CollectionDot({ color }: { color?: string }) {
  return <span className={`inline-block h-2.5 w-2.5 shrink-0 rounded-full ${DOT[known(color)]}`} />;
}

/** A new collection or box, or one's name and colour to change. Renamed onto another's name, the two become
 * one. */
export function CollectionEditor({
  collection,
  box = false,
  onClose,
  onSaved,
}: {
  /** The collection (or box) to change; none = a new one. */
  collection?: CardGroup;
  /** It is a box (a location), not a collection. */
  box?: boolean;
  onClose: () => void;
  onSaved: () => void;
}) {
  const t = useT();
  const kind: GroupKind = box ? "location" : "collection";
  const [name, setName] = useState(collection?.name ?? "");
  const [color, setColor] = useState<BadgeColor>(known(collection?.color));
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const placeholder = box ? t("inventory.session.locationPlaceholder") : t("inventory.collection.placeholder");
  const save = async () => {
    const to = name.trim();
    if (!to) return;
    setBusy(true);
    setError(null);
    // The plain colour is stored as none.
    const stored = color === "gray" ? "" : color;
    try {
      if (collection) await api.editGroup(kind, collection.id, to, stored);
      else await api.createGroup(kind, to, stored);
      onSaved();
      toast(
        t(collection ? "inventory.collection.saved" : box ? "inventory.box.created" : "inventory.collection.created", {
          name: to,
        }),
      );
      onClose();
    } catch (e) {
      setError(errorText(e));
      setBusy(false);
    }
  };
  return (
    <Modal
      title={
        collection
          ? t("inventory.collection.editTitle", { name: collection.name })
          : box
            ? t("inventory.box.create")
            : t("inventory.collection.create")
      }
      width="max-w-md"
      onClose={onClose}
      footer={
        <>
          <button className="btn" onClick={onClose}>
            {t("common.cancel")}
          </button>
          <button className="btn btn-primary" onClick={() => void save()} disabled={busy || !name.trim()}>
            {collection ? t("common.save") : t("newSession.create")}
          </button>
        </>
      }
    >
      <form
        className="space-y-4"
        onSubmit={(e) => {
          e.preventDefault();
          void save();
        }}
      >
        <div className="space-y-1.5">
          <label className="label" htmlFor="collection-name">
            {t("inventory.collection.name")}
          </label>
          <input
            id="collection-name"
            className="input"
            value={name}
            maxLength={80}
            placeholder={placeholder}
            onChange={(e) => setName(e.target.value)}
            autoFocus
          />
          <p className="text-xs text-faint">
            {collection
              ? t(box ? "inventory.box.renameHint" : "inventory.collection.renameHint")
              : t(box ? "inventory.box.hint" : "inventory.collection.hint")}
          </p>
        </div>
        <div className="space-y-1.5">
          <span className="label">{t("inventory.collection.color")}</span>
          <div
            className="flex flex-wrap items-center gap-2"
            role="radiogroup"
            aria-label={t("inventory.collection.color")}
          >
            {COLLECTION_COLORS.map((c) => (
              <button
                key={c}
                type="button"
                role="radio"
                aria-checked={c === color}
                aria-label={t(`inventory.collection.colors.${c}`)}
                title={t(`inventory.collection.colors.${c}`)}
                onClick={() => setColor(c)}
                className={`flex h-7 w-7 items-center justify-center rounded-full ${DOT[c]} ${
                  c === color ? "ring-2 ring-accent ring-offset-2 dark:ring-offset-slate-900" : ""
                }`}
              >
                {c === color && <Check className="h-4 w-4 text-white" />}
              </button>
            ))}
            <span className="flex-1" />
            <CollectionBadge name={name.trim() || placeholder} color={color} />
          </div>
        </div>
        <ErrorNote>{error}</ErrorNote>
      </form>
    </Modal>
  );
}
