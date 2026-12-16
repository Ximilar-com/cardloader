import clsx from "clsx";
import { MoreHorizontal, type LucideIcon } from "lucide-react";
import { useEffect, useRef, useState, type ReactNode } from "react";
import { useT } from "../i18n";

export interface MenuItem {
  label: string;
  icon?: LucideIcon;
  onClick: () => void;
  danger?: boolean;
  disabled?: boolean;
  /** Shown on hover, e.g. why the item is disabled. */
  title?: string;
}

/** A "⋯" button (or one showing `children`) with a dropdown. Fixed positioning, so scrolling tables don't
 * clip it. */
export default function Menu({
  items,
  label: givenLabel,
  small,
  children,
}: {
  items: (MenuItem | null | false)[];
  label?: string;
  /** With `children`: a button as small as those of a selection bar. */
  small?: boolean;
  children?: ReactNode;
}) {
  const t = useT();
  const label = givenLabel ?? t("common.moreActions");
  const [at, setAt] = useState<{ top: number; right: number; up: boolean } | null>(null);
  const button = useRef<HTMLButtonElement>(null);
  const list = items.filter(Boolean) as MenuItem[];

  useEffect(() => {
    if (!at) return;
    const close = () => setAt(null);
    // Escape closes only the menu: taken before the window's other listeners (the detail panel's) and marked
    // as handled.
    const onKey = (e: KeyboardEvent) => {
      if (e.key !== "Escape") return;
      e.preventDefault();
      close();
    };
    window.addEventListener("mousedown", close);
    window.addEventListener("keydown", onKey, true);
    window.addEventListener("resize", close);
    window.addEventListener("scroll", close, true);
    return () => {
      window.removeEventListener("mousedown", close);
      window.removeEventListener("keydown", onKey, true);
      window.removeEventListener("resize", close);
      window.removeEventListener("scroll", close, true);
    };
  }, [at]);

  const toggle = (e: React.MouseEvent) => {
    e.stopPropagation();
    if (at) return setAt(null);
    const r = button.current!.getBoundingClientRect();
    const up = r.bottom + list.length * 34 + 16 > window.innerHeight;
    setAt({ top: up ? r.top : r.bottom, right: window.innerWidth - r.right, up });
  };

  return (
    <>
      <button
        ref={button}
        className={clsx(
          children ? "btn" : "btn btn-ghost px-1.5",
          small && "px-2 py-1 text-xs",
          at && "bg-slate-100 dark:bg-slate-800",
        )}
        onClick={toggle}
        onMouseDown={(e) => e.stopPropagation()}
        aria-label={children ? undefined : label}
        aria-haspopup="menu"
        aria-expanded={!!at}
        title={label}
      >
        {children ?? <MoreHorizontal className="h-4 w-4" />}
      </button>
      {at && (
        <div
          role="menu"
          className="card fixed z-50 min-w-48 py-1 shadow-lg"
          style={{ right: at.right, ...(at.up ? { bottom: window.innerHeight - at.top + 4 } : { top: at.top + 4 }) }}
          onMouseDown={(e) => e.stopPropagation()}
          onClick={(e) => e.stopPropagation()}
        >
          {list.map(({ label, icon: Icon, onClick, danger, disabled, title }) => (
            <button
              key={label}
              role="menuitem"
              disabled={disabled}
              title={title}
              onClick={() => {
                setAt(null);
                onClick();
              }}
              className={clsx(
                "flex w-full items-center gap-2.5 px-3 py-1.5 text-left text-sm disabled:cursor-not-allowed disabled:opacity-40",
                danger
                  ? "text-red-600 enabled:hover:bg-red-50 dark:text-red-400 dark:enabled:hover:bg-red-950/50"
                  : "enabled:hover:bg-slate-100 dark:enabled:hover:bg-slate-800",
              )}
            >
              {Icon && <Icon className="h-4 w-4 shrink-0 opacity-70" />}
              {label}
            </button>
          ))}
        </div>
      )}
    </>
  );
}
