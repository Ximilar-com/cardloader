// Selling on eBay: the table badge, the detail panel section, the "List on eBay" dialog and the one that
// publishes. Cards become unpublished offers (drafts) first; the session page publishes them, to go live at once
// or at a time eBay keeps them from buyers until (scheduled).

import { openLink } from "../lib/open";
import clsx from "clsx";
import { CalendarClock, ExternalLink, Send, Trash2 } from "lucide-react";
import { useEffect, useMemo, useState, type ReactNode } from "react";
import {
  api,
  errorText,
  type CardCondition,
  type EbayListing,
  type EbayPreview,
  type EbayProgress,
  type EbaySettings,
  type EbayStatus,
  type SettingsView,
} from "../lib/api";
import { locale, t, useT } from "../i18n";
import { EBAY_SITES, ebaySite } from "../lib/ebaySites";
import { dateTime, price, today } from "../lib/format";
import Modal, { ErrorNote } from "./Modal";
import { OpenSettings } from "./NewSessionDialog";
import PricedCards, { conditions, defaultNote, parsePrice } from "./PricedCards";
import Select from "./Select";
import Tip from "./Tip";

/** Listings know their policies and where cards ship from. */
export function ebayReady(e: EbaySettings): boolean {
  return !!(e.fulfillmentPolicyId && e.paymentPolicyId && e.returnPolicyId && e.locationKey);
}

export function ebayStatusLabels(): Record<EbayStatus, string> {
  return {
    draft: t("ebay.status.draft"),
    scheduled: t("ebay.status.scheduled"),
    listed: t("ebay.status.listed"),
    sold: t("ebay.status.sold"),
    ended: t("ebay.status.ended"),
  };
}

/** What an eBay job is doing, as the line that follows it says. */
export function ebayJobLabels(): Record<EbayProgress["action"], string> {
  return {
    drafts: t("session.ebay.job.drafts"),
    publish: t("session.ebay.job.publish"),
    update: t("session.ebay.job.update"),
    refresh: t("session.ebay.job.refresh"),
    remove: t("session.ebay.job.remove"),
    "": t("session.ebay.job.working"),
  };
}

const BADGE_STYLES: Record<EbayStatus | "error", string> = {
  draft: "bg-slate-100 text-slate-600 dark:bg-slate-800 dark:text-slate-300",
  scheduled: "bg-violet-100 text-violet-700 dark:bg-violet-950 dark:text-violet-300",
  listed: "bg-blue-100 text-blue-700 dark:bg-blue-950 dark:text-blue-300",
  sold: "bg-emerald-100 text-emerald-700 dark:bg-emerald-950 dark:text-emerald-300",
  ended: "bg-slate-200 text-faint dark:bg-slate-800",
  error: "bg-red-100 text-red-700 dark:bg-red-950 dark:text-red-300",
};

/** The card's eBay state in a few letters; the title says the rest. */
export function EbayBadge({ listing }: { listing?: EbayListing | null }) {
  const t = useT();
  if (!listing) return null;
  const key = listing.error && listing.status !== "sold" ? "error" : (listing.status ?? "error");
  const what =
    listing.status === "scheduled"
      ? t("ebay.badge.scheduled", { when: dateTime(listing.startsAt) })
      : listing.status
        ? t(`ebay.badge.${listing.status}`)
        : "eBay";
  const title = [what, listing.price != null && price(listing.price, listing.currency), listing.error]
    .filter(Boolean)
    .join(" · ");
  return (
    <span className={clsx("rounded px-1 py-0.5 text-2xs font-semibold", BADGE_STYLES[key])} title={title}>
      {listing.status === "sold" ? t("ebay.status.sold") : "eBay"}
    </span>
  );
}

/** Where the card is on eBay, in words: a cell of the Cards page's listings. A listing waiting for its start
 * says when that is, and one eBay refused says why. */
export function EbayState({
  listing,
  changed,
}: {
  listing?: EbayListing | null;
  /** It reads otherwise here than eBay has it. */
  changed?: boolean;
}) {
  const t = useT();
  if (!listing) return <span className="text-faint">—</span>;
  const refused = listing.error && listing.status !== "sold" ? listing.error : null;
  return (
    <span className="min-w-0">
      <span
        className={clsx(
          "inline-block rounded px-1.5 py-0.5 text-2xs font-semibold",
          BADGE_STYLES[listing.status ?? "error"],
        )}
      >
        {listing.status ? ebayStatusLabels()[listing.status] : t("ebay.state.error")}
      </span>
      {changed && (
        <Tip
          className="ml-1 inline-block rounded bg-amber-100 px-1.5 py-0.5 text-2xs font-semibold text-amber-800 dark:bg-amber-950 dark:text-amber-300"
          text={t("ebay.state.changedHint")}
        >
          {t("ebay.state.changed")}
        </Tip>
      )}
      {refused ? (
        <Tip className="block truncate text-xs text-red-600 dark:text-red-400" text={refused}>
          {refused}
        </Tip>
      ) : (
        listing.status === "scheduled" && (
          <span className="block truncate text-xs text-faint">{dateTime(listing.startsAt)}</span>
        )
      )}
    </span>
  );
}

/** The detail panel's eBay part: where the card is, the listing, and what can be done with it. */
export function EbaySection({
  listing,
  busy,
  onPublish,
  onRemove,
}: {
  listing: EbayListing;
  /** An eBay job runs for the session. */
  busy: boolean;
  /** Publish an unpublished listing, or give a scheduled one another start. */
  onPublish: () => void;
  onRemove: () => void;
}) {
  const t = useT();
  const [url, setUrl] = useState<{ id: string; url: string } | null>(null);
  const id = listing.listingId;
  const site = listing.marketplace;

  useEffect(() => {
    if (!id) return;
    let alive = true;
    // On the site the listing is on: ebay.com shows a listing of ebay.de as a buyer abroad sees it.
    api.ebayListingUrl(id, site).then((u) => alive && setUrl({ id, url: u }));
    return () => {
      alive = false;
    };
  }, [id, site]);

  const link = id && url?.id === id ? url.url : null;
  return (
    <section>
      <h3 className="mb-2 text-xs font-semibold tracking-wide text-faint uppercase">eBay</h3>
      <div className="space-y-2 rounded-lg bg-slate-50 px-3 py-2 text-sm dark:bg-slate-900">
        <div className="flex items-center gap-2">
          <span className="font-medium">
            {listing.status ? ebayStatusLabels()[listing.status] : t("ebay.section.notOnEbay")}
          </span>
          {listing.price != null && (
            <span className="text-faint tabular-nums">{price(listing.price, listing.currency)}</span>
          )}
          {listing.marketplace !== "EBAY_US" && (
            <span className="text-xs text-faint">{ebaySite(listing.marketplace)}</span>
          )}
          <span className="flex-1" />
          {link && (
            <button
              className="flex items-center gap-1 text-xs text-accent dark:text-blue-400 hover:underline"
              onClick={() => openLink(link)}
            >
              {t("ebay.section.listing", { id: id ?? "" })} <ExternalLink className="h-3 w-3" />
            </button>
          )}
        </div>
        {listing.status === "draft" && <p className="text-xs text-faint">{t("ebay.section.draftNote")}</p>}
        {listing.status === "scheduled" && (
          <p className="text-xs text-faint">{t("ebay.section.scheduledNote", { when: dateTime(listing.startsAt) })}</p>
        )}
        {listing.error && <p className="selectable text-xs text-red-600 dark:text-red-400">{listing.error}</p>}
        {listing.status !== "sold" && (
          <div className="flex gap-2">
            {listing.status === "draft" && (
              <button className="btn px-2 py-0.5 text-xs" disabled={busy} onClick={onPublish}>
                <Send className="h-3 w-3" /> {t("ebay.section.publish")}
              </button>
            )}
            {listing.status === "scheduled" && (
              <button className="btn px-2 py-0.5 text-xs" disabled={busy} onClick={onPublish}>
                <CalendarClock className="h-3 w-3" /> {t("ebay.section.reschedule")}
              </button>
            )}
            {listing.status !== null && (
              <button className="btn px-2 py-0.5 text-xs" disabled={busy} onClick={onRemove}>
                <Trash2 className="h-3 w-3" />{" "}
                {listing.status === "listed" ? t("ebay.section.endListing") : t("ebay.section.remove")}
              </button>
            )}
          </div>
        )}
      </div>
    </section>
  );
}

/** How far ahead a listing's start may be (`ebay::sync::SOONEST`, `LATEST`). */
const SOONEST_MS = 5 * 60_000;
const LATEST_MS = 21 * 24 * 3_600_000;

/** A moment as a date field and a time field hold it, here. */
function fieldsOf(at: Date): { date: string; time: string } {
  const two = (n: number) => String(n).padStart(2, "0");
  return { date: today(at), time: `${two(at.getHours())}:${two(at.getMinutes())}` };
}

/** This computer's time zone as the language abbreviates it ("CET", "GMT+1"). */
function zoneOf(at: Date): string {
  const parts = new Intl.DateTimeFormat(locale(), { timeZoneName: "short" }).formatToParts(at);
  return parts.find((p) => p.type === "timeZoneName")?.value ?? "";
}

/**
 * Publishes unpublished listings: live at once, or at a time eBay keeps them from buyers until. For a listing
 * that is scheduled already (`scheduled`: its start) only the time is asked, and the listing is moved to it.
 */
export function EbayPublishDialog({
  sessionId,
  ids,
  count,
  scheduled,
  onClose,
}: {
  /** The session whose listings they are; null: the cards are of any sessions. */
  sessionId: string | null;
  /** The cards; null: all of the session's unpublished listings. */
  ids: number[] | null;
  count: number;
  scheduled?: string | null;
  onClose: () => void;
}) {
  const t = useT();
  const moving = scheduled != null;
  // When the dialog opened: what the times typed are held against (the app checks again when it publishes).
  const [opened] = useState(() => Date.now());
  const [later, setLater] = useState(moving);
  const [fields, setFields] = useState(() => {
    const was = scheduled ? new Date(scheduled).getTime() : NaN;
    if (was > opened + SOONEST_MS) return fieldsOf(new Date(was));
    // Tomorrow, at the hour that comes next.
    const hour = 3_600_000;
    return fieldsOf(new Date(Math.ceil((opened + 24 * hour) / hour) * hour));
  });
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);

  const start = later ? new Date(`${fields.date}T${fields.time}`) : null;
  const at = start?.getTime() ?? NaN;
  const problem = !later
    ? null
    : Number.isNaN(at)
      ? ""
      : at < opened + SOONEST_MS
        ? t("session.publish.tooSoon")
        : at > opened + LATEST_MS
          ? t("session.publish.tooLate")
          : null;
  const submit = () => {
    setBusy(true);
    setError(null);
    api
      .ebayPublish(sessionId, ids ?? undefined, start?.toISOString())
      .then(onClose)
      .catch((e) => {
        setError(errorText(e));
        setBusy(false);
      });
  };

  return (
    <Modal
      title={moving ? t("session.publish.move.title", { count }) : t("session.publish.title")}
      width="max-w-md"
      onClose={onClose}
      footer={
        <>
          <button className="btn" onClick={onClose}>
            {t("common.cancel")}
          </button>
          <button className="btn btn-primary" disabled={busy || problem != null} onClick={submit}>
            {moving
              ? t("session.publish.move.confirm")
              : later
                ? t("session.publish.schedule", { count })
                : t("session.publish.confirm", { count })}
          </button>
        </>
      }
    >
      <div className="space-y-3 text-sm text-slate-600 dark:text-slate-300">
        <p>{moving ? t("session.publish.move.text", { count }) : t("session.publish.text", { count })}</p>
        {!moving && (
          <label className="flex items-start gap-2">
            <input
              type="checkbox"
              className="mt-0.5 h-4 w-4 accent-[var(--color-accent)]"
              checked={later}
              onChange={(e) => setLater(e.target.checked)}
            />
            <span>{t("session.publish.later")}</span>
          </label>
        )}
        {later && (
          <>
            <div className="flex items-end gap-3">
              <div>
                <label className="label" htmlFor="ebay-start-date">
                  {t("session.publish.date")}
                </label>
                <input
                  id="ebay-start-date"
                  type="date"
                  className="input"
                  value={fields.date}
                  min={today(new Date(opened))}
                  max={today(new Date(opened + LATEST_MS))}
                  onChange={(e) => setFields({ ...fields, date: e.target.value })}
                />
              </div>
              <div>
                <label className="label" htmlFor="ebay-start-time">
                  {t("session.publish.time")}
                </label>
                <input
                  id="ebay-start-time"
                  type="time"
                  className="input"
                  value={fields.time}
                  onChange={(e) => setFields({ ...fields, time: e.target.value })}
                />
              </div>
              <span className="pb-2 text-xs text-faint">{zoneOf(new Date(opened))}</span>
            </div>
            {problem && <p className="text-xs text-red-600 dark:text-red-400">{problem}</p>}
            <p className="text-xs text-faint">{t("session.publish.laterHint")}</p>
          </>
        )}
        <ErrorNote>{error}</ErrorNote>
      </div>
    </Modal>
  );
}

/** Turns identified cards into unpublished eBay listings at the prices shown: a session's, or the cards given,
 * of any sessions (the Cards page's ticked ones). */
export function EbayListDialog({
  sessionId,
  itemIds,
  onClose,
}: {
  sessionId: string | null;
  itemIds?: number[];
  onClose: () => void;
}) {
  const t = useT();
  const [settings, setSettings] = useState<SettingsView | null>(null);
  const [cards, setCards] = useState<EbayPreview[] | null>(null);
  const [chosen, setChosen] = useState<Set<number>>(new Set());
  const [prices, setPrices] = useState<Record<number, string>>({});
  // "": the condition chosen for each card (its listing options), which one chosen here would replace.
  const [condition, setCondition] = useState<CardCondition | "">("");
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    api
      .getSettings()
      .then(setSettings)
      .catch((e) => setError(errorText(e)));
    (sessionId ? api.ebayPreview(sessionId) : api.ebayPreviewCards(itemIds ?? []))
      .then((list) => {
        setCards(list);
        // A session's cards that are on eBay already are chosen only to change them; cards the user ticked
        // were chosen for this.
        setChosen(new Set(list.filter((c) => !c.problem && (!!itemIds || !c.ebay?.status)).map((c) => c.itemId)));
        setPrices(Object.fromEntries(list.map((c) => [c.itemId, c.price != null ? c.price.toFixed(2) : ""])));
      })
      .catch((e) => setError(errorText(e)));
  }, [sessionId, itemIds]);

  const site = settings?.ebay.marketplace || "EBAY_US";
  // A card that can't be listed (sold, or on another site) isn't, however it came to be chosen.
  const picked = useMemo(
    () => (cards ?? []).filter((c) => chosen.has(c.itemId) && listable(c, site)),
    [cards, chosen, site],
  );
  const unpriced = picked.filter((c) => parsePrice(prices[c.itemId]) == null).length;
  const total = picked.reduce((sum, c) => sum + (parsePrice(prices[c.itemId]) ?? 0), 0);
  const ungraded = picked.some((c) => c.condition === "Ungraded");
  // The selling site's: a card that is on another site already is shown in that one's.
  const currency = (settings && EBAY_SITES.find((s) => s.id === site)?.currency) || cards?.[0]?.currency || "USD";
  const missing = !settings
    ? null
    : !settings.ebayConnected
      ? t("ebay.list.connectFirst")
      : !ebayReady(settings.ebay)
        ? t("ebay.list.policiesFirst")
        : null;
  const submit = () => {
    setBusy(true);
    setError(null);
    const items = picked.map((c) => ({ itemId: c.itemId, price: parsePrice(prices[c.itemId])! }));
    api
      .ebayCreateDrafts(sessionId, items, condition || null)
      .then(onClose)
      .catch((e) => {
        setError(errorText(e));
        setBusy(false);
      });
  };

  return (
    <Modal
      title={t("ebay.list.title")}
      width="max-w-3xl"
      onClose={onClose}
      footer={
        <>
          <span className="mr-auto self-center text-sm text-faint">
            {t("ebay.list.total", {
              cards: t("common.cards", { count: picked.length }),
              total: price(total, currency),
            })}
            {unpriced > 0 && (
              <span className="text-red-600 dark:text-red-400">
                {" "}
                · {t("ebay.list.withoutPrice", { count: unpriced })}
              </span>
            )}
          </span>
          <button className="btn" onClick={onClose}>
            {t("common.cancel")}
          </button>
          <button
            className="btn btn-primary"
            disabled={busy || !!missing || !settings || picked.length === 0 || unpriced > 0}
            onClick={submit}
          >
            {busy ? t("ebay.list.starting") : t("ebay.list.createDrafts", { count: picked.length })}
          </button>
        </>
      }
    >
      <div className="space-y-4">
        {missing && (
          <ErrorNote>
            <div className="flex items-center gap-3">
              <span className="flex-1">{missing}</span>
              <OpenSettings section="ebay" onOpen={onClose} />
            </div>
          </ErrorNote>
        )}
        <p className="text-sm text-faint">
          {settings?.ebay.sandbox
            ? t("ebay.list.introSandbox", { site: ebaySite(site), currency })
            : t("ebay.list.intro", { site: ebaySite(site), currency })}
        </p>
        <div className="flex items-end gap-4">
          <div className="w-72">
            <div className="label">{t("ebay.list.condition")}</div>
            <Select
              value={condition}
              options={[
                { value: "" as const, label: t("ebay.list.conditionOwn"), hint: t("ebay.list.conditionOwnHint") },
                ...conditions(),
              ]}
              onChange={setCondition}
              disabled={!ungraded}
              aria-label={t("ebay.list.condition")}
            />
          </div>
          <p className="pb-2 text-xs text-faint">{t("ebay.list.gradedNote")}</p>
        </div>
        <ErrorNote>{error}</ErrorNote>
        {!cards ? (
          <p className="text-sm text-faint">{t("ebay.list.loadingCards")}</p>
        ) : cards.length === 0 ? (
          <p className="text-sm text-faint">{t("ebay.list.noCards")}</p>
        ) : (
          <PricedCards
            cards={cards}
            chosen={chosen}
            onChosen={setChosen}
            prices={prices}
            onPrices={setPrices}
            can={(c) => listable(c, site)}
            note={(c) => ebayNote(c, site)}
            badge={(c) => <EbayBadge listing={c.ebay} />}
            verb="listed"
            currency={currency}
          />
        )}
      </div>
    </Modal>
  );
}

/** An offer stays on its site: a card on another one is removed there first. */
function elsewhere(c: EbayPreview, site: string): boolean {
  return !!c.ebay?.status && c.ebay.marketplace !== site;
}

function listable(c: EbayPreview, site: string): boolean {
  return !c.problem && c.ebay?.status !== "sold" && !elsewhere(c, site);
}

function ebayNote(c: EbayPreview, site: string): ReactNode {
  const note = defaultNote(c);
  if (c.problem) return note;
  // Without a problem the note is plain text.
  if (c.ebay?.status === "sold") return t("ebay.note.sold");
  if (elsewhere(c, site)) return t("ebay.note.elsewhere", { site: ebaySite(c.ebay!.marketplace) });
  if (c.ebay?.status === "listed") return t("ebay.note.live", { note: String(note) });
  if (c.ebay?.status === "scheduled") return t("ebay.note.scheduled", { note: String(note) });
  if (c.ebay?.status === "draft") return t("ebay.note.draft", { note: String(note) });
  return note;
}
