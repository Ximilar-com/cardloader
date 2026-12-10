// The pick list: sold cards that are still where they are kept, grouped by that place in the order one walks the
// boxes, each ticked off as it is pulled. Printable.

import { ImageOff, MapPin, Printer } from "lucide-react";
import { useEffect, useMemo, useState } from "react";
import { Link } from "react-router-dom";
import { CollectionBadge, colorsOf, saleText, useInventory } from "../components/Inventory";
import { ErrorNote } from "../components/Modal";
import { toastError } from "../components/Toast";
import { rich, useT } from "../i18n";
import { api, errorText, NO_GROUP, onItemUpdated, type CardRow } from "../lib/api";
import { byShelf, fileUrl } from "../lib/format";

/** Every sold card to pull; more than this is a backlog no list helps with. */
const AT_MOST = 5000;

export default function PickListPage() {
  const t = useT();
  const [cards, setCards] = useState<CardRow[] | null>(null);
  const [error, setError] = useState<string | null>(null);
  // A box with a colour is headed by its badge.
  const [inventory] = useInventory();
  const boxColors = useMemo(() => colorsOf(inventory?.locations), [inventory]);

  useEffect(() => {
    api
      .searchCards({ text: "", filter: "all", stock: "to_pick", collectionId: null, locationId: null }, AT_MOST)
      .then((r) => setCards(r.cards))
      .catch((e) => setError(errorText(e)));
  }, []);

  // A card ticked here stays on the page, crossed out, until the page is opened again: a tick by mistake is
  // taken back where it was made. One that is in stock again leaves.
  useEffect(() => {
    const un = onItemUpdated((item) =>
      setCards((list) => list && list.flatMap((c) => (c.id !== item.id ? [c] : item.sold ? [{ ...c, ...item }] : []))),
    );
    return () => void un.then((f) => f());
  }, []);

  const groups = useMemo(() => {
    const by = new Map<string, CardRow[]>();
    for (const c of cards ?? []) {
      const key = c.location.trim();
      // Places that differ only by case are one place.
      const known = [...by.keys()].find((k) => byShelf.compare(k, key) === 0) ?? key;
      by.set(known, [...(by.get(known) ?? []), c]);
    }
    // Cards kept nowhere come last: they are the ones to look for.
    return [...by.entries()].sort(([a], [b]) => (!a ? 1 : !b ? -1 : byShelf.compare(a, b)));
  }, [cards]);

  const left = (cards ?? []).filter((c) => !c.sold?.picked).length;
  const pull = (ids: number[], picked = true) => void api.pickItems(ids, picked).catch(toastError);

  return (
    <div className="flex h-full flex-col print:block print:h-auto">
      <header className="border-b border-slate-200 px-6 pt-4 pb-3 dark:border-slate-800">
        <div className="flex items-center gap-3">
          <h1 className="flex-1 text-lg font-semibold">{t("inventory.pick.title")}</h1>
          {cards && (
            <span className="text-sm text-slate-500">
              {rich(t("inventory.pick.count", { count: left }), {
                b: (s) => <b className="text-slate-800 tabular-nums dark:text-slate-100">{s}</b>,
              })}
            </span>
          )}
          <button
            className="btn print:hidden"
            disabled={!cards?.length}
            onClick={() => void api.printPage().catch(toastError)}
          >
            <Printer className="h-4 w-4" /> {t("inventory.pick.print")}
          </button>
        </div>
        <p className="mt-0.5 text-xs text-slate-500 print:hidden">{t("inventory.pick.intro")}</p>
      </header>

      {error && (
        <div className="px-4 pt-3">
          <ErrorNote>{error}</ErrorNote>
        </div>
      )}

      <div className="min-h-0 flex-1 overflow-y-auto px-6 py-4 print:overflow-visible">
        {cards && cards.length === 0 && (
          <div className="flex h-full flex-col items-center justify-center gap-2 text-center text-sm text-slate-500">
            <span className="font-medium text-slate-700 dark:text-slate-200">{t("inventory.pick.empty")}</span>
            <span className="max-w-sm">{t("inventory.pick.emptyHint")}</span>
            <Link to="/cards" className="btn mt-1">
              {t("inventory.pick.goToCards")}
            </Link>
          </div>
        )}
        <div className="space-y-6">
          {groups.map(([location, list]) => {
            const waiting = list.filter((c) => !c.sold?.picked);
            return (
              <section key={location} className="break-inside-avoid">
                <div className="mb-1.5 flex items-center gap-2 border-b border-slate-200 pb-1.5 dark:border-slate-800">
                  <MapPin className="h-4 w-4 shrink-0 text-slate-400" />
                  <h2 className="flex min-w-0 flex-1 items-center gap-2 text-sm font-semibold">
                    {boxColors.get(list[0]?.locationId ?? NO_GROUP) ? (
                      <CollectionBadge name={location} color={boxColors.get(list[0]?.locationId ?? NO_GROUP)} />
                    ) : (
                      <span className="truncate">{location || t("inventory.pick.noLocation")}</span>
                    )}
                    <span className="font-normal text-slate-500 tabular-nums">{waiting.length}</span>
                  </h2>
                  {waiting.length > 1 && (
                    <button
                      className="btn px-2 py-1 text-xs print:hidden"
                      onClick={() => pull(waiting.map((c) => c.id))}
                    >
                      {t("inventory.pick.pullAll")}
                    </button>
                  )}
                </div>
                {!location && (
                  <p className="mb-1.5 text-xs text-slate-500 print:hidden">{t("inventory.pick.noLocationHint")}</p>
                )}
                <ul>
                  {list.map((c) => {
                    const pulled = !!c.sold?.picked;
                    return (
                      <li key={c.id}>
                        <label className="flex items-center gap-3 rounded-md px-1 py-1.5 hover:bg-slate-50 dark:hover:bg-slate-900">
                          <input
                            type="checkbox"
                            className="h-4 w-4 shrink-0 accent-[var(--color-accent)]"
                            checked={pulled}
                            onChange={(e) => pull([c.id], e.target.checked)}
                            aria-label={t("inventory.pick.pulled")}
                          />
                          <Thumb src={fileUrl(c.thumbPath)} />
                          <span className={pulled ? "min-w-0 flex-1 text-slate-400 line-through" : "min-w-0 flex-1"}>
                            <span className="block truncate text-sm font-medium" title={c.fullName}>
                              {c.name || c.fullName}
                              {c.slab && (
                                <span className="ml-2 text-xs font-normal text-slate-500">
                                  {c.slab.company} {c.slab.grade}
                                </span>
                              )}
                            </span>
                            <span className="block truncate text-xs text-slate-500">
                              {[c.setName, c.cardNumber && `#${c.cardNumber}`, c.sessionName]
                                .filter(Boolean)
                                .join(" · ")}
                            </span>
                          </span>
                          {c.sold && (
                            <span className="shrink-0 text-right text-xs text-slate-500">{saleText(t, c.sold)}</span>
                          )}
                        </label>
                      </li>
                    );
                  })}
                </ul>
              </section>
            );
          })}
        </div>
      </div>
    </div>
  );
}

function Thumb({ src }: { src?: string }) {
  if (!src)
    return (
      <span className="flex h-11 w-8 shrink-0 items-center justify-center rounded bg-slate-100 dark:bg-slate-800">
        <ImageOff className="h-3.5 w-3.5 text-slate-400" />
      </span>
    );
  return <img src={src} alt="" loading="lazy" className="h-11 w-8 shrink-0 rounded object-contain shadow-xs" />;
}
