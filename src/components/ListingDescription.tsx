// A listing's description in the seller's own words: the wording every eBay listing gets (Settings › Selling)
// or one listing's own (its options). Plain text in which a part of the card is named in braces, as in a title
// template; `listing::described` writes what eBay is sent, and the preview under the field asks it.

import clsx from "clsx";
import { useEffect, useRef, useState } from "react";
import { useT } from "../i18n";
import { api, errorText, MAX_DESCRIPTION, type DescriptionPreview } from "../lib/api";

/** The parts offered under the field: Cardloader's own description first, then what sellers name most. The
 * others of a title template (`{game}`, `{brand}`, `{series}`, `{team}`, `{serial}`, `{features}`) work when typed. */
const PARTS = ["details", "title", "name", "set", "number", "year", "grade", "certificate"] as const;

export function DescriptionField({
  value,
  onChange,
  itemId,
  everyListing = false,
  placeholder,
  label,
}: {
  value: string;
  onChange: (text: string) => void;
  /** The card whose listing the preview shows; none = the newest card. */
  itemId?: number;
  /** The wording of every listing (Settings), not one listing's own. */
  everyListing?: boolean;
  placeholder?: string;
  label: string;
}) {
  const t = useT();
  const field = useRef<HTMLTextAreaElement>(null);
  /** Puts a part where the cursor is, on a line of its own when it is Cardloader's whole description. */
  const insert = (part: string) => {
    const el = field.current;
    const [from, to] = el ? [el.selectionStart, el.selectionEnd] : [value.length, value.length];
    const text = `{${part}}`;
    const next = (value.slice(0, from) + text + value.slice(to)).slice(0, MAX_DESCRIPTION);
    onChange(next);
    // After React has put the new text into the field.
    requestAnimationFrame(() => {
      el?.focus();
      el?.setSelectionRange(from + text.length, from + text.length);
    });
  };
  return (
    <div className="space-y-2">
      <textarea
        ref={field}
        className="input min-h-28 text-sm leading-snug"
        maxLength={MAX_DESCRIPTION}
        value={value}
        onChange={(e) => onChange(e.target.value)}
        placeholder={placeholder}
        aria-label={label}
      />
      <div className="flex flex-wrap items-center gap-1.5 text-xs text-faint">
        {t("ebay.description.insert")}
        {PARTS.map((part) => (
          <button
            key={part}
            type="button"
            className="rounded border border-slate-300 bg-white px-1.5 py-0.5 font-mono text-slate-700 hover:border-accent dark:border-slate-700 dark:bg-slate-900 dark:text-slate-200"
            onClick={() => insert(part)}
            title={part === "details" ? t("ebay.description.details") : undefined}
          >
            {`{${part}}`}
          </button>
        ))}
      </div>
      <p className="text-xs text-faint">{t("ebay.description.hint")}</p>
      <Preview itemId={itemId} text={value} everyListing={everyListing} />
    </div>
  );
}

/** How the description reads for a card, asked again a moment after the text changes. */
function Preview({ itemId, text, everyListing }: { itemId?: number; text: string; everyListing: boolean }) {
  const t = useT();
  const [shown, setShown] = useState<DescriptionPreview | null>(null);
  const [error, setError] = useState<string | null>(null);
  useEffect(() => {
    let live = true;
    // The wording of every listing is shown without the card's own; a listing's own over the saved wording.
    const query = everyListing ? { itemId, wording: text, own: "" } : { itemId, own: text };
    const timer = setTimeout(
      () =>
        api
          .previewDescription(query)
          .then((p) => {
            if (!live) return;
            setShown(p);
            setError(null);
          })
          .catch((e) => live && setError(errorText(e))),
      shown ? 300 : 0,
    );
    return () => {
      live = false;
      clearTimeout(timer);
    };
    // `shown` only says whether this is the first time: the preview follows the text.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [itemId, text, everyListing]);
  if (error) return <p className="text-xs text-faint">{t("ebay.description.noPreview", { error })}</p>;
  if (!shown) return null;
  const tooLong = shown.length > shown.limit;
  return (
    <div
      className={clsx(
        "rounded-md border px-3 py-2",
        tooLong
          ? "border-red-300 dark:border-red-900"
          : "border-slate-200 bg-slate-50 dark:border-slate-800 dark:bg-slate-950",
      )}
    >
      <div className="mb-1 text-2xs font-medium tracking-wide text-faint uppercase">
        {t("ebay.description.preview")}
      </div>
      <p className="max-h-48 overflow-y-auto text-sm leading-snug break-words whitespace-pre-line">{shown.text}</p>
      {tooLong && (
        <p className="mt-2 text-xs text-red-600 dark:text-red-400">
          {t("ebay.description.tooLong", { length: shown.length, limit: shown.limit })}
        </p>
      )}
    </div>
  );
}
