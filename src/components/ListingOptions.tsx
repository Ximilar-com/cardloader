// What a card's eBay listing asks apart from the card itself: its price, an ungraded card's condition, Best
// Offer, the shipping policy, what it says of the card (language, country of origin, autograph, vintage), a
// description of its own and, for one listing, the seller's own label (SKU).
// One dialog for one listing or for all the ticked ones, where every part starts as "leave as it is".

import { useEffect, useMemo, useState, type ReactNode } from "react";
import { rich, useT } from "../i18n";
import { api, errorText, MAX_SKU, type CardCondition, type ListingEdit, type Named, type YesNo } from "../lib/api";
import { listPrice, type Row } from "../lib/cardview";
import { ebayCountries, ebayLanguages } from "../lib/ebayLists";
import { currencySymbol, parseAmount } from "../lib/format";
import { DescriptionField } from "./ListingDescription";
import Modal, { ErrorNote } from "./Modal";
import { Check } from "./NewSessionDialog";
import { adjustPrice, conditions, parsePrice } from "./PricedCards";
import Select from "./Select";
import { toast } from "./Toast";

/** A part that isn't changed. */
const KEEP = "keep";
type PriceMode = typeof KEEP | "set" | "percent" | "change";
type Offers = typeof KEEP | "on" | "off";

/** A yes or no of a listing as the dialog's choice. */
const said = (value: boolean | null | undefined): YesNo => (value == null ? "" : value ? "yes" : "no");

/** A percent as typed: 1 to 99, or nothing. */
function share(text: string): number | null | undefined {
  if (!text.trim()) return null;
  const n = parseAmount(text);
  return n != null && n >= 1 && n < 100 ? n : undefined;
}

export default function ListingOptionsDialog({
  rows,
  onClose,
  onPolicies,
}: {
  /** The cards, with their listings read (`Row.listing`). */
  rows: Row[];
  onClose: () => void;
  /** The site's shipping policies, once read: the table names a listing's policy with them. */
  onPolicies?: (policies: Named[]) => void;
}) {
  const t = useT();
  const one = rows.length === 1 ? rows[0] : null;
  const plan = one?.plan;
  const currency = rows[0]?.listing?.currency ?? "USD";
  const ungraded = rows.filter((r) => r.listing?.ungraded != null);
  // Comics have other item specifics, and none of these.
  const cards = rows.filter((r) => r.idType !== "comics");

  const [mode, setMode] = useState<PriceMode>(one ? "set" : KEEP);
  const [amount, setAmount] = useState(one ? (listPrice(one)?.value.toFixed(2) ?? "") : "");
  const [percent, setPercent] = useState("100");
  const [ninetyNine, setNinetyNine] = useState(true);
  const [min, setMin] = useState("0.99");
  const [by, setBy] = useState("-10");
  const [condition, setCondition] = useState<CardCondition | typeof KEEP>(
    one ? one.listing?.ungraded || "near_mint" : KEEP,
  );
  const [note, setNote] = useState<string | null>(one ? (plan?.conditionNote ?? "") : null);
  const [offers, setOffers] = useState<Offers>(one ? (plan?.bestOffer ? "on" : "off") : KEEP);
  const [accept, setAccept] = useState(plan?.acceptPercent ? String(plan.acceptPercent) : "");
  const [decline, setDecline] = useState(plan?.declinePercent ? String(plan.declinePercent) : "");
  const [shipping, setShipping] = useState<string>(one ? (plan?.shippingPolicy ?? "") : KEEP);
  const [language, setLanguage] = useState<string>(one ? (plan?.language ?? "") : KEEP);
  const [country, setCountry] = useState<string>(one ? (plan?.country ?? "") : KEEP);
  const [signed, setSigned] = useState<YesNo | typeof KEEP>(one ? said(plan?.autographed) : KEEP);
  const [vintage, setVintage] = useState<YesNo | typeof KEEP>(one ? said(plan?.vintage) : KEEP);
  /** The listings' own description; null = left as it is (many listings start so). */
  const [description, setDescription] = useState<string | null>(one ? (plan?.description ?? "") : null);
  const [label, setLabel] = useState(plan?.sku ?? "");
  /** The label one listing has on eBay, or had when it was last prepared: read with the card. */
  const [sku, setSku] = useState<string | null>(null);
  // eBay keeps an offer under the label it was made with.
  const onEbay = !!one?.ebay?.status && ["draft", "scheduled", "listed"].includes(one.ebay.status);
  const labelOk = /^[A-Za-z0-9._-]*$/.test(label.trim()) && !/^cl-/i.test(label.trim());
  // Named in the app's language when the dialog opens.
  const languages = useMemo(() => ebayLanguages(), []);
  const countries = useMemo(() => ebayCountries(), []);
  const [policies, setPolicies] = useState<Named[] | null>(null);
  const [policiesError, setPoliciesError] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [saving, setSaving] = useState(false);

  // The seller's shipping policies on the site sold on: read from eBay when the dialog opens.
  useEffect(() => {
    api
      .ebaySetup()
      .then((setup) => {
        setPolicies(setup.fulfillmentPolicies);
        onPolicies?.(setup.fulfillmentPolicies);
      })
      .catch((e) => setPoliciesError(errorText(e)));
    // Once: the callback is the page's and changes with every render.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, []);

  const oneId = one ? Number(one.key) : null;
  useEffect(() => {
    if (oneId == null) return;
    let live = true;
    api
      .getItem(oneId)
      .then((card) => live && setSku(card.ebaySku ?? null))
      .catch(() => {});
    return () => {
      live = false;
    };
  }, [oneId]);

  const [a, d] = [share(accept), share(decline)];
  const sharesOk = a !== undefined && d !== undefined && (a == null || d == null || d < a);
  /** The price a card's listing gets, if the price part gives it one. */
  const priceOf = (r: Row): number | null | undefined => {
    switch (mode) {
      case KEEP:
        return undefined;
      case "set":
        return amount.trim() ? parsePrice(amount) : 0;
      case "percent": {
        const p = parseAmount(percent);
        const lowest = min.trim() ? parseAmount(min) : 0;
        if (p == null || p <= 0 || p > 1000 || lowest == null) return null;
        // The card's own price, where it is one in the listing's currency.
        return r.price != null && r.price > 0 && r.priceCurrency === r.listing?.currency
          ? adjustPrice(r.price, p, ninetyNine, lowest)
          : undefined;
      }
      case "change": {
        const p = parseAmount(by.replace("+", ""));
        const at = listPrice(r);
        if (p == null || p <= -100 || p > 1000) return null;
        return at ? Math.max(0.01, Math.round(at.value * (100 + p)) / 100) : undefined;
      }
    }
  };
  const prices = rows.map(priceOf);
  const priceOk = !prices.includes(null);
  const unpriced = mode === "percent" || mode === "change" ? prices.filter((p) => p === undefined).length : 0;

  const save = () => {
    const edits = rows.map((r, i): ListingEdit => {
      const edit: ListingEdit = { itemId: Number(r.key) };
      const price = prices[i];
      if (price != null) edit.price = price;
      if (r.listing?.ungraded != null) {
        if (condition !== KEEP && condition !== (r.listing.ungraded || (one ? "near_mint" : "")))
          edit.condition = condition;
        if (note != null) edit.conditionNote = note;
      }
      if (offers !== KEEP) {
        edit.bestOffer = offers === "on";
        if (offers === "on") {
          edit.acceptPercent = a ?? 0;
          edit.declinePercent = d ?? 0;
        }
      }
      if (shipping !== KEEP) edit.shippingPolicy = shipping;
      if (r.idType !== "comics") {
        if (language !== KEEP) edit.language = language;
        if (country !== KEEP) edit.country = country;
        if (signed !== KEEP) edit.autographed = signed;
        if (vintage !== KEEP) edit.vintage = vintage;
      }
      if (description != null && !(one && description.trim() === (plan?.description ?? ""))) {
        edit.description = description;
      }
      if (one && !onEbay && label.trim() !== (plan?.sku ?? "")) edit.sku = label.trim();
      return edit;
    });
    setSaving(true);
    api
      .planListings(edits)
      .then((n) => {
        toast(n > 0 ? t("ebay.options.done", { count: n }) : t("ebay.options.none"));
        onClose();
      })
      .catch((e) => setError(errorText(e)))
      .finally(() => setSaving(false));
  };

  const field = (value: string, set: (v: string) => void, label: string, width = "w-16") => (
    <input
      className={`input ${width} py-0.5 text-right tabular-nums`}
      inputMode="decimal"
      value={value}
      onChange={(e) => set(e.target.value)}
      aria-label={label}
    />
  );
  const keep = { value: KEEP, label: t("ebay.options.keep") } as const;
  const unsaid = { value: "" as const, label: t("ebay.options.specifics.notSaid") };
  const yesNo = [
    { value: "yes" as const, label: t("common.yes") },
    { value: "no" as const, label: t("common.no") },
  ];
  /** A code's options, with the listing's own where this version's list doesn't have it. */
  const coded = (options: { value: string; label: string }[], chosen: string) => [
    ...(one ? [] : [keep]),
    unsaid,
    ...options,
    ...(chosen && chosen !== KEEP && !options.some((o) => o.value === chosen)
      ? [{ value: chosen, label: chosen }]
      : []),
  ];

  return (
    <Modal
      title={one ? t("ebay.options.titleOne", { seq: one.seq }) : t("ebay.options.title", { count: rows.length })}
      width="max-w-xl"
      onClose={onClose}
      footer={
        <>
          <button className="btn" onClick={onClose}>
            {t("common.cancel")}
          </button>
          <button className="btn btn-primary" onClick={save} disabled={saving || !priceOk || !sharesOk || !labelOk}>
            {t("common.save")}
          </button>
        </>
      }
    >
      <p className="mb-4 text-xs text-faint">{t("ebay.options.hint")}</p>
      <div className="space-y-4">
        <Part label={t("ebay.options.price.label", { currency })}>
          <Select
            className="w-60 py-1 text-sm"
            aria-label={t("ebay.options.price.label", { currency })}
            value={mode}
            onChange={setMode}
            options={[
              ...(one ? [] : [keep]),
              { value: "set" as const, label: t("ebay.options.price.set") },
              { value: "percent" as const, label: t("ebay.options.price.percent") },
              { value: "change" as const, label: t("ebay.options.price.change") },
            ]}
          />
          {mode === "set" && (
            <label className="flex items-center gap-1.5 text-sm">
              {currencySymbol(currency)}
              {field(amount, setAmount, t("ebay.options.price.set"), "w-24")}
            </label>
          )}
          {mode === "percent" && (
            <div className="flex flex-wrap items-center gap-x-3 gap-y-2 text-sm">
              <label className="flex items-center gap-1.5">
                {rich(t("ebay.options.price.percentOf"), {
                  field: () => field(percent, setPercent, t("ebay.options.price.percent")),
                })}
              </label>
              <Check label={t("market.priced.endIn99")} checked={ninetyNine} onChange={setNinetyNine} />
              <label className="flex items-center gap-1.5">
                {rich(t("market.priced.atLeast", { currency: currencySymbol(currency) }), {
                  field: () => field(min, setMin, t("market.priced.lowestPrice")),
                })}
              </label>
            </div>
          )}
          {mode === "change" && (
            <label className="flex items-center gap-1.5 text-sm">
              {rich(t("ebay.options.price.changeBy"), {
                field: () => field(by, setBy, t("ebay.options.price.change")),
              })}
            </label>
          )}
          {unpriced > 0 && priceOk && (
            <p className="text-xs text-amber-700 dark:text-amber-400">
              {t("ebay.options.price.skipped", { count: unpriced, currency })}
            </p>
          )}
        </Part>

        {ungraded.length > 0 && (
          <Part label={t("ebay.options.condition.label")}>
            <Select
              className="w-60 py-1 text-sm"
              aria-label={t("ebay.options.condition.label")}
              value={condition}
              onChange={setCondition}
              options={[...(one ? [] : [keep]), ...conditions()]}
            />
            <div className="flex items-start gap-2">
              {!one && (
                <Check
                  label={t("ebay.options.condition.note")}
                  checked={note != null}
                  onChange={(on) => setNote(on ? "" : null)}
                />
              )}
              {note != null && (
                <textarea
                  className="input min-h-14 flex-1 text-sm"
                  maxLength={1000}
                  value={note}
                  onChange={(e) => setNote(e.target.value)}
                  placeholder={t("ebay.options.condition.notePlaceholder")}
                  aria-label={t("ebay.options.condition.note")}
                />
              )}
            </div>
          </Part>
        )}

        <Part label={t("ebay.options.offers.label")}>
          <Select
            className="w-60 py-1 text-sm"
            aria-label={t("ebay.options.offers.label")}
            value={offers}
            onChange={setOffers}
            options={[
              ...(one ? [] : [keep]),
              { value: "off" as const, label: t("ebay.options.offers.none") },
              { value: "on" as const, label: t("ebay.options.offers.allowed") },
            ]}
          />
          {offers === "on" && (
            <>
              <label className="flex items-center gap-1.5 text-sm">
                {rich(t("ebay.options.offers.accept"), {
                  field: () => field(accept, setAccept, t("ebay.options.offers.acceptLabel")),
                })}
              </label>
              <label className="flex items-center gap-1.5 text-sm">
                {rich(t("ebay.options.offers.decline"), {
                  field: () => field(decline, setDecline, t("ebay.options.offers.declineLabel")),
                })}
              </label>
              <p className={sharesOk ? "text-xs text-faint" : "text-xs text-red-600 dark:text-red-400"}>
                {t("ebay.options.offers.hint")}
              </p>
            </>
          )}
        </Part>

        <Part label={t("ebay.options.shipping.label")}>
          <Select
            className="w-full py-1 text-sm"
            aria-label={t("ebay.options.shipping.label")}
            value={shipping}
            onChange={setShipping}
            options={[
              ...(one ? [] : [keep]),
              { value: "", label: t("ebay.options.shipping.usual") },
              ...(policies ?? []).map((p) => ({ value: p.id, label: p.name })),
              // The listing's own, while the policies aren't read (or it is no longer one of them).
              ...(shipping && shipping !== KEEP && !policies?.some((p) => p.id === shipping)
                ? [{ value: shipping, label: shipping }]
                : []),
            ]}
          />
          {policiesError && (
            <p className="text-xs text-amber-700 dark:text-amber-400">
              {t("ebay.options.shipping.failed", { error: policiesError })}
            </p>
          )}
        </Part>

        {cards.length > 0 && (
          <Part label={t("ebay.options.specifics.label")}>
            <Specific label={t("ebay.options.specifics.language")}>
              <Select
                className="w-60 py-1 text-sm"
                aria-label={t("ebay.options.specifics.language")}
                value={language}
                onChange={setLanguage}
                options={coded(languages, language)}
              />
            </Specific>
            <Specific label={t("ebay.options.specifics.country")}>
              <Select
                className="w-60 py-1 text-sm"
                aria-label={t("ebay.options.specifics.country")}
                value={country}
                onChange={setCountry}
                options={coded(countries, country)}
              />
            </Specific>
            <Specific label={t("ebay.options.specifics.autographed")}>
              <Select
                className="w-60 py-1 text-sm"
                aria-label={t("ebay.options.specifics.autographed")}
                value={signed}
                onChange={setSigned}
                options={[
                  ...(one ? [] : [keep]),
                  { value: "" as const, label: t("ebay.options.specifics.byFeatures") },
                  ...yesNo,
                ]}
              />
            </Specific>
            <Specific label={t("ebay.options.specifics.vintage")}>
              <Select
                className="w-60 py-1 text-sm"
                aria-label={t("ebay.options.specifics.vintage")}
                value={vintage}
                onChange={setVintage}
                options={[...(one ? [] : [keep]), unsaid, ...yesNo]}
              />
            </Specific>
            <p className="text-xs text-faint">{t("ebay.options.specifics.hint")}</p>
          </Part>
        )}

        <Part label={t("ebay.options.description.label")}>
          {!one && (
            <Check
              label={t("ebay.options.description.own")}
              checked={description != null}
              onChange={(on) => setDescription(on ? "" : null)}
            />
          )}
          {description != null ? (
            <DescriptionField
              value={description}
              onChange={setDescription}
              itemId={Number(rows[0].key)}
              label={t("ebay.options.description.label")}
              placeholder={t("ebay.options.description.placeholder")}
            />
          ) : (
            <p className="text-xs text-faint">{t("ebay.options.description.kept")}</p>
          )}
        </Part>

        {one && (
          <Part label={t("ebay.options.sku.label")}>
            <input
              className="input w-72 py-1 font-mono text-sm"
              maxLength={MAX_SKU}
              value={onEbay ? (sku ?? "") : label}
              onChange={(e) => setLabel(e.target.value)}
              disabled={onEbay}
              placeholder={t("ebay.options.sku.automatic")}
              spellCheck={false}
              aria-label={t("ebay.options.sku.label")}
            />
            <p className={labelOk ? "text-xs text-faint" : "text-xs text-red-600 dark:text-red-400"}>
              {onEbay ? t("ebay.options.sku.locked") : t("ebay.options.sku.hint")}
            </p>
            {!onEbay && !label.trim() && sku && (
              <p className="text-xs text-faint">{t("ebay.options.sku.last", { sku })}</p>
            )}
          </Part>
        )}
      </div>
      <div className="mt-4">
        <ErrorNote>{error}</ErrorNote>
      </div>
    </Modal>
  );
}

/** One item specific: its name and its choice on a line. */
function Specific({ label, children }: { label: string; children: ReactNode }) {
  return (
    <div className="flex items-center gap-3 text-sm">
      <span className="w-32 shrink-0">{label}</span>
      {children}
    </div>
  );
}

function Part({ label, children }: { label: string; children: ReactNode }) {
  return (
    <section className="grid grid-cols-[9rem_1fr] gap-x-4">
      <h3 className="pt-1.5 text-sm font-medium">{label}</h3>
      <div className="min-w-0 space-y-2">{children}</div>
    </section>
  );
}
