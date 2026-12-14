// Choosing a session's cards for a marketplace and pricing each: the table the eBay, TCGplayer and Whatnot
// dialogs share.

import clsx from "clsx";
import { Percent } from "lucide-react";
import { useState, type ReactNode } from "react";
import { rich, t as translate, useT } from "../i18n";
import type { CardCondition, EbayPreview } from "../lib/api";
import { currencySymbol, fileUrl, parseAmount } from "../lib/format";
import { Check } from "./NewSessionDialog";
import type { SelectOption } from "./Select";
import { CustomTitleMark, leftOutText, TitleCount } from "./TitleParts";

/** The conditions of ungraded cards: the labels are marketplace condition names (English), the hints translated. */
export function conditions(): SelectOption<CardCondition>[] {
  return [
    { value: "near_mint", label: "Near Mint or better" },
    { value: "excellent", label: "Excellent", hint: translate("market.conditionHint.excellent") },
    { value: "very_good", label: "Very Good", hint: translate("market.conditionHint.veryGood") },
    { value: "poor", label: "Poor", hint: translate("market.conditionHint.poor") },
  ];
}

/** A price as typed, if it is one. */
export function parsePrice(text: string | undefined): number | null {
  const n = parseAmount(text ?? "");
  return n != null && n > 0 ? Math.round(n * 100) / 100 : null;
}

/** A price from the market price: `percent` of it, ending in .99 if asked, never below `min`. */
export function adjustPrice(market: number, percent: number, ninetyNine: boolean, min: number): number {
  let p = (market * percent) / 100;
  if (ninetyNine) p = Math.max(0, Math.ceil(p) - 0.01);
  return Math.round(Math.max(p, min) * 100) / 100;
}

/** The note under a card: its category and condition, or why it can't go. */
export function defaultNote(c: EbayPreview): ReactNode {
  if (c.problem) return <span className="text-amber-700 dark:text-amber-400">{c.problem}</span>;
  return [c.category, c.condition].filter(Boolean).join(" · ");
}

export default function PricedCards({
  cards,
  chosen,
  onChosen,
  prices,
  onPrices,
  can,
  note = defaultNote,
  badge,
  verb,
  showPrices = true,
  currency = "USD",
}: {
  cards: EbayPreview[];
  chosen: Set<number>;
  onChosen: (chosen: Set<number>) => void;
  prices: Record<number, string>;
  onPrices: (prices: Record<number, string>) => void;
  /** The card can be chosen. */
  can: (c: EbayPreview) => boolean;
  note?: (c: EbayPreview) => ReactNode;
  badge?: (c: EbayPreview) => ReactNode;
  /** What happens to the chosen cards. */
  verb: "listed" | "exported";
  showPrices?: boolean;
  /** The prices' currency: the marketplace's. */
  currency?: string;
}) {
  const t = useT();
  const [adjusting, setAdjusting] = useState(false);
  const open = cards.filter(can);
  const all = open.length > 0 && open.every((c) => chosen.has(c.itemId));
  const toggle = (id: number, on: boolean) => {
    const next = new Set(chosen);
    if (on) next.add(id);
    else next.delete(id);
    onChosen(next);
  };
  return (
    <div className="rounded-md border border-slate-200 dark:border-slate-800">
      <div className="flex items-center gap-3 border-b border-slate-200 bg-slate-50 px-3 py-1.5 text-xs text-faint dark:border-slate-800 dark:bg-slate-900">
        <Check
          label={
            all
              ? t("market.priced.allCards")
              : t(verb === "listed" ? "market.priced.canBeListed" : "market.priced.canBeExported", {
                  count: open.length,
                })
          }
          checked={all}
          onChange={(on) => onChosen(on ? new Set(open.map((c) => c.itemId)) : new Set())}
        />
        <span className="flex-1" />
        {showPrices && (
          <button
            className={clsx(
              "flex items-center gap-1 text-accent dark:text-blue-400 hover:underline",
              adjusting && "font-medium",
            )}
            onClick={() => setAdjusting(!adjusting)}
          >
            <Percent className="h-3 w-3" /> {t("market.priced.adjustPrices")}
          </button>
        )}
        {showPrices && <span className="w-28 text-right">{t("market.priced.priceIn", { currency })}</span>}
      </div>
      {showPrices && adjusting && (
        <AdjustPrices
          currency={currency}
          onApply={(percent, ninetyNine, min) => {
            const next = { ...prices };
            for (const c of cards)
              if (chosen.has(c.itemId) && c.price != null)
                next[c.itemId] = adjustPrice(c.price, percent, ninetyNine, min).toFixed(2);
            onPrices(next);
          }}
        />
      )}
      <ul className="max-h-[45vh] divide-y divide-slate-100 overflow-y-auto dark:divide-slate-900">
        {cards.map((c) => (
          <CardRow
            key={c.itemId}
            card={c}
            enabled={can(c)}
            chosen={chosen.has(c.itemId)}
            onChoose={(on) => toggle(c.itemId, on)}
            price={prices[c.itemId] ?? ""}
            onPrice={(v) => onPrices({ ...prices, [c.itemId]: v })}
            note={note(c)}
            badge={badge?.(c)}
            showPrice={showPrices}
            currency={currency}
          />
        ))}
      </ul>
    </div>
  );
}

/** Sets the chosen cards' prices from their market price at once. */
function AdjustPrices({
  currency,
  onApply,
}: {
  currency: string;
  onApply: (percent: number, ninetyNine: boolean, min: number) => void;
}) {
  const t = useT();
  const [percent, setPercent] = useState("100");
  const [ninetyNine, setNinetyNine] = useState(true);
  const [min, setMin] = useState("0.99");
  const p = Number(percent.replace(",", "."));
  const m = min.trim() === "" ? 0 : parseAmount(min);
  const valid = Number.isFinite(p) && p > 0 && p <= 1000 && m != null && m >= 0;
  return (
    <div className="flex flex-wrap items-center gap-x-3 gap-y-2 border-b border-slate-200 bg-accent/5 px-3 py-2 text-sm dark:border-slate-800">
      <label className="flex items-center gap-1.5">
        {rich(t("market.priced.percentOfMarket"), {
          field: () => (
            <input
              className="input w-16 py-0.5 text-right tabular-nums"
              inputMode="decimal"
              value={percent}
              onChange={(e) => setPercent(e.target.value)}
              aria-label={t("market.priced.percentLabel")}
            />
          ),
        })}
      </label>
      <Check label={t("market.priced.endIn99")} checked={ninetyNine} onChange={setNinetyNine} />
      <label className="flex items-center gap-1.5">
        {rich(t("market.priced.atLeast", { currency: currencySymbol(currency) }), {
          field: () => (
            <input
              className="input w-16 py-0.5 text-right tabular-nums"
              inputMode="decimal"
              value={min}
              onChange={(e) => setMin(e.target.value)}
              aria-label={t("market.priced.lowestPrice")}
            />
          ),
        })}
      </label>
      <span className="flex-1" />
      <button
        className="btn btn-primary px-2 py-0.5 text-xs"
        disabled={!valid}
        onClick={() => onApply(p, ninetyNine, m ?? 0)}
      >
        {t("market.priced.apply")}
      </button>
    </div>
  );
}

function CardRow({
  card: c,
  enabled,
  chosen,
  onChoose,
  price: value,
  onPrice,
  note,
  badge,
  showPrice,
  currency,
}: {
  card: EbayPreview;
  showPrice: boolean;
  currency: string;
  enabled: boolean;
  chosen: boolean;
  onChoose: (on: boolean) => void;
  price: string;
  onPrice: (v: string) => void;
  note: ReactNode;
  badge?: ReactNode;
}) {
  const t = useT();
  const bad = showPrice && chosen && parsePrice(value) == null;
  const symbol = currencySymbol(currency);
  return (
    <li className={clsx("flex items-center gap-3 px-3 py-2", !enabled && "opacity-60")}>
      <input
        type="checkbox"
        className="h-4 w-4 shrink-0 accent-[var(--color-accent)]"
        checked={chosen}
        disabled={!enabled}
        onChange={(e) => onChoose(e.target.checked)}
        aria-label={t("market.priced.choose", { seq: String(c.seq) })}
      />
      {c.thumbPath ? (
        <img src={fileUrl(c.thumbPath)} alt="" className="h-10 w-auto max-w-[30px] rounded object-contain" />
      ) : (
        <span className="h-10 w-[30px] rounded bg-slate-100 dark:bg-slate-800" />
      )}
      <div className="min-w-0 flex-1">
        <div className="flex items-center gap-1.5">
          <span className="text-xs text-faint tabular-nums">{c.seq}</span>
          <span
            className="truncate text-sm font-medium"
            title={[c.title, leftOutText(c.leftOut)].filter(Boolean).join("\n")}
          >
            {c.title || "—"}
          </span>
          {c.customTitle && <CustomTitleMark />}
          {c.title && !c.problem && <TitleCount text={c.title} />}
          {badge}
        </div>
        <div className="truncate text-xs text-faint">{note}</div>
      </div>
      <div className={clsx("relative w-28 shrink-0", !showPrice && "hidden")}>
        <span className="pointer-events-none absolute top-1/2 left-2.5 -translate-y-1/2 text-sm text-faint">
          {symbol}
        </span>
        <input
          className={clsx(
            "input text-right tabular-nums",
            symbol.length > 1 ? "pl-11" : "pl-6",
            bad && "border-red-400 ring-1 ring-red-300",
          )}
          inputMode="decimal"
          value={value}
          placeholder={t("market.priced.price")}
          disabled={!enabled}
          onChange={(e) => {
            onPrice(e.target.value);
            if (e.target.value.trim()) onChoose(true);
          }}
          aria-label={t("market.priced.priceOf", { seq: String(c.seq) })}
        />
      </div>
    </li>
  );
}
