// Tips: a short text shown by something while the pointer or the focus is on it, all with one look.
//
// `Tip` is a span (or a div) that explains itself, in place of a native `title`, which takes a second to show
// and can't be styled. Screen readers get the text as the element's description; the keyboard reaches it only
// where the element can be focused, and a table's marks aren't made so (a row would be a dozen tab stops).
// `InfoTip` is an (i) beside a field's label saying what the field is and where its value comes from: a
// button, so it has the focus, and a click keeps it open.
// A native `title` stays right for a button's name and for the whole of a text that is cut short.
//
// The bubble is rendered into <body> and fixed-positioned: nothing clips it, and a virtualized table's rows are
// positioned with a transform, which a fixed-positioned child would be laid out against.

import clsx from "clsx";
import { Info } from "lucide-react";
import { useEffect, useId, useRef, useState, type HTMLAttributes, type ReactNode } from "react";
import { createPortal } from "react-dom";
import { useT } from "../i18n";

/** The look of every tip; the dashboard's charts place their own (`DashboardPage`). */
export const BUBBLE =
  "rounded-md bg-slate-900 px-2 py-1 text-xs text-white shadow-lg dark:bg-slate-100 dark:text-slate-900";

/** How long the pointer rests on something before its tip shows: moving across a table shows none. */
const DELAY = 350;
const GAP = 6;
/** The room kept to the window's edges. */
const EDGE = 8;

function Bubble({
  id,
  anchor,
  wide,
  children,
}: {
  id: string;
  anchor: HTMLElement;
  /** A paragraph under its anchor, starting where it starts; else a line or two centred over it. */
  wide?: boolean;
  children: ReactNode;
}) {
  // Placed once it is in the page and its size is known, before it is painted.
  const place = (el: HTMLDivElement | null) => {
    if (!el) return;
    const r = anchor.getBoundingClientRect();
    const [w, h] = [el.offsetWidth, el.offsetHeight];
    const [above, below] = [r.top - h - GAP, r.bottom + GAP];
    const [fitsAbove, fitsBelow] = [above >= EDGE, below + h <= window.innerHeight - EDGE];
    const top = wide ? (fitsBelow || !fitsAbove ? below : above) : fitsAbove || !fitsBelow ? above : below;
    const left = wide ? r.left - EDGE : r.left + r.width / 2 - w / 2;
    el.style.left = `${Math.max(EDGE, Math.min(left, window.innerWidth - w - EDGE))}px`;
    el.style.top = `${Math.max(EDGE, top)}px`;
  };
  return createPortal(
    <div
      ref={place}
      id={id}
      role="tooltip"
      className={clsx(
        "pointer-events-none fixed top-0 left-0 z-50 max-w-[calc(100vw-16px)]",
        BUBBLE,
        wide ? "w-80 px-3 py-2 leading-5" : "w-max max-w-xs whitespace-pre-line",
      )}
    >
      {children}
    </div>,
    document.body,
  );
}

/** Closes an open tip when what it points at moves or the user is done with it. */
function useCloses(open: boolean, close: () => void, outsideOf?: { current: HTMLElement | null }) {
  useEffect(() => {
    if (!open) return;
    const outside = (e: Event) => {
      if (!outsideOf?.current?.contains(e.target as Node)) close();
    };
    // Before the window's other listeners, and marked as handled, so a dialog around doesn't close too.
    const onEscape = (e: KeyboardEvent) => {
      if (e.key !== "Escape") return;
      e.preventDefault();
      close();
    };
    window.addEventListener("mousedown", outside);
    window.addEventListener("scroll", close, true);
    window.addEventListener("resize", close);
    window.addEventListener("keydown", onEscape, true);
    return () => {
      window.removeEventListener("mousedown", outside);
      window.removeEventListener("scroll", close, true);
      window.removeEventListener("resize", close);
      window.removeEventListener("keydown", onEscape, true);
    };
    // `close` and the ref are the caller's own each render: the listeners follow `open`.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [open]);
}

/** A span (`as="div"`: a div) with `text` as its tip; without a text it is only the span. */
export default function Tip({
  text,
  as: Tag = "span",
  children,
  ...rest
}: { text?: string | null; as?: "span" | "div" } & HTMLAttributes<HTMLElement>) {
  const [anchor, setAnchor] = useState<HTMLElement | null>(null);
  const timer = useRef<number | undefined>(undefined);
  const id = useId();
  const hide = () => {
    window.clearTimeout(timer.current);
    setAnchor(null);
  };
  useCloses(!!anchor, hide);
  useEffect(() => () => window.clearTimeout(timer.current), []);
  if (!text) return <Tag {...rest}>{children}</Tag>;
  return (
    <Tag
      {...rest}
      aria-description={text}
      onMouseEnter={(e) => {
        const el = e.currentTarget;
        window.clearTimeout(timer.current);
        timer.current = window.setTimeout(() => setAnchor(el), DELAY);
      }}
      onMouseLeave={hide}
      onFocus={(e) => setAnchor(e.currentTarget)}
      onBlur={hide}
    >
      {children}
      {anchor && (
        <Bubble id={id} anchor={anchor}>
          {text}
        </Bubble>
      )}
    </Tag>
  );
}

/** An (i) to put beside a field's label: its text shows on hover and focus, and stays after a click. */
export function InfoTip({ children }: { children: ReactNode }) {
  const t = useT();
  const [anchor, setAnchor] = useState<HTMLElement | null>(null);
  // A click keeps it open after the pointer leaves.
  const pinned = useRef(false);
  const button = useRef<HTMLButtonElement>(null);
  const id = useId();
  const hide = () => {
    pinned.current = false;
    setAnchor(null);
  };
  useCloses(!!anchor, hide, button);
  return (
    <>
      <button
        ref={button}
        type="button"
        className="rounded-full text-icon hover:text-accent dark:hover:text-blue-400"
        aria-label={t("common.whatIsThis")}
        aria-expanded={!!anchor}
        aria-describedby={anchor ? id : undefined}
        onMouseEnter={(e) => setAnchor(e.currentTarget)}
        onMouseLeave={() => !pinned.current && setAnchor(null)}
        onFocus={(e) => setAnchor(e.currentTarget)}
        onBlur={hide}
        onClick={(e) => {
          if (anchor && pinned.current) return hide();
          pinned.current = true;
          setAnchor(e.currentTarget);
        }}
      >
        <Info className="h-3.5 w-3.5" />
      </button>
      {anchor && (
        <Bubble id={id} anchor={anchor} wide>
          {children}
        </Bubble>
      )}
    </>
  );
}
