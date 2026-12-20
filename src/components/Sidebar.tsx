import clsx from "clsx";
import {
  ClipboardList,
  Download,
  Folders,
  LayoutDashboard,
  Layers,
  MessageSquare,
  Settings,
  Store,
  WalletCards,
} from "lucide-react";
import { NavLink, useLocation, useNavigate } from "react-router-dom";
import { openLink, ximilarWebsite } from "../lib/open";
import ximilarLogo from "../assets/ximilar.svg";
import { useT, type Key } from "../i18n";
import { useUpdate } from "../lib/update";
import { hasTypedKeys, isUnsaved, useUnsavedSettings } from "../pages/SettingsPage";
import { useInventory } from "./Inventory";
import Logo from "./Logo";
import Tip from "./Tip";

const NAV = [
  { to: "/", label: "sidebar.nav.home" as Key, icon: LayoutDashboard, match: [] as string[] },
  { to: "/chat", label: "sidebar.nav.chat" as Key, icon: MessageSquare, match: ["/chat"] },
  { to: "/sessions", label: "sidebar.nav.sessions" as Key, icon: Layers, match: ["/sessions", "/remote"] },
  { to: "/cards", label: "sidebar.nav.cards" as Key, icon: WalletCards, match: ["/cards"] },
  { to: "/marketplaces", label: "sidebar.nav.marketplaces" as Key, icon: Store, match: ["/marketplaces"] },
  { to: "/collections", label: "inventory.places.nav" as Key, icon: Folders, match: ["/collections"] },
  { to: "/picklist", label: "inventory.nav" as Key, icon: ClipboardList, match: ["/picklist"] },
  { to: "/settings", label: "sidebar.nav.settings" as Key, icon: Settings, match: ["/settings"] },
];

export default function Sidebar() {
  const { pathname } = useLocation();
  const unsaved = useUnsavedSettings((s) => isUnsaved(s.saved, s.draft) || hasTypedKeys(s));
  const update = useUpdate((s) => (s.status === "available" ? s.info?.version : null));
  const navigate = useNavigate();
  const t = useT();
  // Sold cards still in their boxes: the pick list says how many.
  const toPull = useInventory()[0]?.toPick ?? 0;
  return (
    <nav className="flex w-[92px] shrink-0 flex-col items-center bg-rail py-3 text-white print:hidden">
      <div className="mb-5 flex flex-col items-center" title="Cardloader">
        <Logo className="h-10 w-10" />
        <span className="mt-1 text-2xs font-semibold tracking-wide text-white/80">cardloader</span>
      </div>
      <div className="flex flex-1 flex-col items-center gap-1">
        {NAV.map(({ to, label, icon: Icon, match }) => (
          <NavLink
            key={to}
            to={to}
            end={to === "/"}
            className={({ isActive }) => {
              const active = isActive || match.some((m) => pathname.startsWith(m));
              return clsx(
                "flex w-[84px] flex-col items-center gap-1 rounded-lg py-2 text-2xs font-medium transition-colors",
                active ? "bg-rail-active text-white" : "text-white/70 hover:bg-rail-hover hover:text-white",
              );
            }}
          >
            <span className="relative">
              <Icon className="h-5 w-5" strokeWidth={1.8} />
              {to === "/picklist" && toPull > 0 && (
                <Tip
                  className="absolute -top-1.5 -right-2.5 min-w-4 rounded-full bg-amber-400 px-1 text-center text-2xs leading-4 font-semibold text-slate-900 tabular-nums"
                  text={t("inventory.toPull", { count: toPull })}
                >
                  {toPull > 99 ? "99+" : toPull}
                </Tip>
              )}
              {to === "/settings" && unsaved && (
                <Tip
                  className="absolute -top-0.5 -right-1 h-2 w-2 rounded-full bg-amber-400"
                  text={t("sidebar.unsavedSettings")}
                  aria-label={t("sidebar.unsavedSettings")}
                />
              )}
            </span>
            {/* Long words (Einstellungen) break with a hyphen rather than spill out of the rail. */}
            <span className="max-w-full px-0.5 text-center leading-tight break-words hyphens-auto">{t(label)}</span>
          </NavLink>
        ))}
      </div>
      {/* In Settings the About tab carries the dot instead. */}
      {update && !pathname.startsWith("/settings") && (
        <button
          className="mb-2 flex w-16 flex-col items-center gap-1 rounded-lg bg-emerald-600/90 py-2 text-2xs font-medium text-white hover:bg-emerald-600"
          title={t("sidebar.updateAvailable", { version: update })}
          onClick={() => navigate("/settings", { state: { section: "about" } })}
        >
          <Download className="h-5 w-5" strokeWidth={1.8} />
          {t("sidebar.update")}
        </button>
      )}
      <a
        href={ximilarWebsite("sidebar")}
        onClick={(e) => {
          e.preventDefault();
          void openLink(ximilarWebsite("sidebar"));
        }}
        className="mt-3 px-2 opacity-70 transition-opacity hover:opacity-100"
        title={t("sidebar.poweredBy")}
      >
        <img src={ximilarLogo} alt="Ximilar" className="w-14" />
      </a>
    </nav>
  );
}
