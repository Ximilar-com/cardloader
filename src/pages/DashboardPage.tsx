import clsx from "clsx";
import {
  AlertTriangle,
  ChevronRight,
  Eye,
  FileSpreadsheet,
  FolderOpen,
  KeyRound,
  Play,
  Plus,
  ScanLine,
  Settings2,
  Wand2,
} from "lucide-react";
import { useEffect, useState, type ReactNode } from "react";
import { Link } from "react-router-dom";
import { ErrorNote } from "../components/Modal";
import NewSessionDialog, { GAME_LABELS } from "../components/NewSessionDialog";
import { useSetupWizard } from "../components/SetupWizard";
import StatusChip from "../components/StatusChip";
import {
  api,
  errorText,
  onSessionDeleted,
  onSessionUpdated,
  type Session,
  type SettingsView,
  type SourceKind,
} from "../lib/api";
import { locale, useT } from "../i18n";
import {
  dateTime,
  engineLabels,
  engineOf,
  gradingLabels,
  idModeLabels,
  addMoney,
  amountLines,
  sourceLabels,
  taskLabels,
} from "../lib/format";

const SOURCE_ICONS = { folder: FolderOpen, watch_folder: Eye, scanner: ScanLine, csv: FileSpreadsheet };
/** Enough days for the activity chart's 53 weeks, whichever day a week starts on. */
const ACTIVITY_DAYS = 53 * 7;

/** A local date as the backend's day key, `YYYY-MM-DD`. */
function dayKey(d: Date): string {
  const pad = (n: number) => String(n).padStart(2, "0");
  return `${d.getFullYear()}-${pad(d.getMonth() + 1)}-${pad(d.getDate())}`;
}

function daysBack(n: number, from = new Date()): Date {
  return new Date(from.getFullYear(), from.getMonth(), from.getDate() - n);
}

/** A step of 1, 2 or 5 times a power of ten that splits `max` into about three gridlines. */
function niceStep(max: number): number {
  const rough = max / 3;
  const power = 10 ** Math.floor(Math.log10(Math.max(1, rough)));
  return Math.max(1, [1, 2, 5, 10].map((m) => m * power).find((step) => step >= rough) ?? 10 * power);
}

export default function DashboardPage() {
  const t = useT();
  const show = useSetupWizard((s) => s.show);
  const [settings, setSettings] = useState<SettingsView | null>(null);
  const [cards, setCards] = useState<Map<string, number> | null>(null);
  const [calls, setCalls] = useState(0);
  const [sessions, setSessions] = useState<Session[] | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [creating, setCreating] = useState<SourceKind | null>(null);

  useEffect(() => {
    const fail = (e: unknown) => setError(errorText(e));
    api.getSettings().then(setSettings).catch(fail);
    api
      .dashboardActivity(ACTIVITY_DAYS)
      .then((days) => {
        setCards(new Map(days.map((d) => [d.date, d.cards])));
        const week = dayKey(daysBack(6));
        setCalls(days.filter((d) => d.date >= week).reduce((n, d) => n + d.calls, 0));
      })
      .catch(fail);
    api.listSessions().then(setSessions).catch(fail);
    // Sessions an agent creates or deletes come and go too.
    const un = onSessionUpdated((s) =>
      setSessions(
        (list) => list && (list.some((x) => x.id === s.id) ? list.map((x) => (x.id === s.id ? s : x)) : [s, ...list]),
      ),
    );
    const unDeleted = onSessionDeleted((id) => setSessions((list) => list && list.filter((x) => x.id !== id)));
    return () => {
      void un.then((f) => f());
      void unDeleted.then((f) => f());
    };
  }, []);

  const resume = (id: string) => api.runSession(id).catch((e) => setError(errorText(e)));

  const sources = settings?.defaultSources.length ? settings.defaultSources : (["folder"] as SourceKind[]);

  return (
    <div className="flex h-full flex-col">
      <header className="flex items-center gap-3 border-b border-slate-200 px-6 py-4 dark:border-slate-800">
        <h1 className="flex-1 text-lg font-semibold">{t("dashboard.title")}</h1>
        {sources.slice(1).map((kind) => {
          const Icon = SOURCE_ICONS[kind];
          return (
            <button key={kind} className="btn" onClick={() => setCreating(kind)}>
              <Icon className="h-4 w-4" /> {sourceLabels()[kind]}
            </button>
          );
        })}
        <button className="btn btn-primary" onClick={() => setCreating(sources[0])}>
          <Plus className="h-4 w-4" /> {t("dashboard.newSession")}
        </button>
      </header>
      <div className="min-h-0 flex-1 overflow-y-auto p-6">
        <div className="mx-auto max-w-5xl space-y-5">
          <ErrorNote>{error}</ErrorNote>
          {sessions && <Totals sessions={sessions} calls={calls} />}
          {settings && sessions && <Attention settings={settings} sessions={sessions} onResume={resume} />}
          <div className="grid grid-cols-[3fr_2fr] gap-5">
            <Card title={t("dashboard.lastWeek")}>{cards && <WeekBars cards={cards} />}</Card>
            <Card
              title={t("dashboard.defaultsTitle")}
              action={
                settings && (
                  <button className="btn btn-ghost px-2 py-1 text-xs" onClick={() => show(settings)}>
                    <Wand2 className="h-3.5 w-3.5" /> {t("dashboard.runSetupAgain")}
                  </button>
                )
              }
            >
              {settings && <Defaults settings={settings} />}
            </Card>
          </div>
          <Card title={t("dashboard.activity")}>{cards && <WeeklyActivity cards={cards} />}</Card>
          <Card
            title={t("dashboard.lastSessions")}
            action={
              <Link
                to="/sessions"
                className="flex items-center gap-0.5 text-xs font-medium text-accent dark:text-blue-400 hover:underline"
              >
                {t("dashboard.allSessions")} <ChevronRight className="h-3.5 w-3.5" />
              </Link>
            }
          >
            {sessions && <LastSessions sessions={sessions.slice(0, 3)} onNew={() => setCreating(sources[0])} />}
          </Card>
        </div>
      </div>
      {creating && <NewSessionDialog initialKind={creating} onClose={() => setCreating(null)} />}
    </div>
  );
}

function Card({ title, action, children }: { title: string; action?: ReactNode; children: ReactNode }) {
  return (
    <section className="card p-5">
      <div className="mb-4 flex min-h-7 items-center justify-between gap-3">
        <h2 className="text-sm font-semibold">{title}</h2>
        {action}
      </div>
      {children}
    </section>
  );
}

/** Cards analysed on each of the last 7 days, today last. */
function WeekBars({ cards }: { cards: Map<string, number> }) {
  const t = useT();
  const [hover, setHover] = useState<number | null>(null);
  const days = Array.from({ length: 7 }, (_, i) => {
    const date = daysBack(6 - i);
    return { date, n: cards.get(dayKey(date)) ?? 0 };
  });
  const total = days.reduce((sum, d) => sum + d.n, 0);
  const max = Math.max(1, ...days.map((d) => d.n));
  const PLOT = 140;

  return (
    <div>
      <div className="mb-4">
        <span className="text-3xl font-semibold tabular-nums">{total.toLocaleString(locale())}</span>
        <span className="ml-2 text-sm text-faint">{t("dashboard.week.cardsAnalysed")}</span>
      </div>
      <div className="relative flex gap-2 border-b border-slate-200 dark:border-slate-700" style={{ height: PLOT }}>
        {days.map((d, i) => (
          <div
            key={i}
            className="relative flex flex-1 items-end justify-center"
            onMouseEnter={() => setHover(i)}
            onMouseLeave={() => setHover(null)}
          >
            {hover === i && (
              <div
                className="pointer-events-none absolute z-10 rounded-md bg-slate-900 px-2 py-1 text-xs whitespace-nowrap text-white shadow-lg dark:bg-slate-100 dark:text-slate-900"
                style={{ bottom: Math.max(4, (d.n / max) * (PLOT - 8)) + 6 }}
              >
                {t("dashboard.week.dayCards", {
                  count: d.n,
                  date: d.date.toLocaleDateString(locale(), { weekday: "short", month: "short", day: "numeric" }),
                })}
              </div>
            )}
            {d.n > 0 && (
              <div
                className={clsx("w-full max-w-10 rounded-t", hover === i ? "bg-accent-hover" : "bg-accent")}
                style={{ height: Math.max(4, (d.n / max) * (PLOT - 8)) }}
              />
            )}
          </div>
        ))}
      </div>
      <div className="mt-1.5 flex gap-2">
        {days.map((d, i) => (
          <div key={i} className={clsx("flex-1 text-center text-xs", i === 6 ? "font-medium" : "text-faint")}>
            {i === 6 ? t("dashboard.week.today") : d.date.toLocaleDateString(locale(), { weekday: "short" })}
          </div>
        ))}
      </div>
    </div>
  );
}

/** Cards analysed in each of the last 53 weeks (this one so far, last), on a scale, with the year's figures. */
function WeeklyActivity({ cards }: { cards: Map<string, number> }) {
  const t = useT();
  const [hover, setHover] = useState<number | null>(null);
  const today = new Date();
  // Weeks run Monday to Sunday (ISO 8601), whatever the app's language: English would otherwise start them on Sunday.
  const thisWeek = daysBack((today.getDay() + 6) % 7, today);
  const weeks = Array.from({ length: 53 }, (_, i) => {
    const start = daysBack((52 - i) * 7, thisWeek);
    const all = Array.from({ length: 7 }, (_, d) => daysBack(-d, start));
    const days = all.filter((d) => d <= today);
    const counts = days.map((d) => cards.get(dayKey(d)) ?? 0);
    return {
      start,
      end: days[days.length - 1],
      // A month's name goes under the week its 1st falls in.
      month: all.find((d) => d.getDate() === 1),
      n: counts.reduce((sum, n) => sum + n, 0),
      active: counts.filter((n) => n > 0).length,
    };
  });
  const total = weeks.reduce((sum, w) => sum + w.n, 0);
  if (!total) return <p className="text-sm text-slate-600 dark:text-slate-400">{t("dashboard.weekly.none")}</p>;

  const activeDays = weeks.reduce((sum, w) => sum + w.active, 0);
  const busiest = weeks.reduce((best, w) => (w.n > best.n ? w : best));
  const step = niceStep(busiest.n);
  const top = Math.ceil(busiest.n / step) * step;
  const ticks = Array.from({ length: top / step + 1 }, (_, i) => i * step);
  const PLOT = 160;
  const range = (w: (typeof weeks)[number]) =>
    new Intl.DateTimeFormat(locale(), {
      month: "short",
      day: "numeric",
      year: w.start.getFullYear() === today.getFullYear() ? undefined : "numeric",
    }).formatRange(w.start, w.end);
  const figures: [string, string][] = [
    [total.toLocaleString(locale()), t("dashboard.weekly.total", { count: total })],
    [activeDays.toLocaleString(locale()), t("dashboard.weekly.activeDays", { count: activeDays })],
    [busiest.n.toLocaleString(locale()), t("dashboard.weekly.busiest", { count: busiest.n, range: range(busiest) })],
  ];

  return (
    <div>
      <dl className="mb-5 flex flex-wrap gap-x-10 gap-y-3">
        {figures.map(([value, label]) => (
          <div key={label} className="flex flex-col-reverse">
            <dt className="text-sm text-slate-600 dark:text-slate-400">{label}</dt>
            <dd className="text-xl font-semibold">{value}</dd>
          </div>
        ))}
      </dl>
      <div className="flex" aria-hidden>
        <div className="relative w-10 shrink-0 text-xs text-slate-600 tabular-nums dark:text-slate-400">
          {ticks.map((v) => (
            <span key={v} className="absolute right-2 translate-y-1/2" style={{ bottom: (v / top) * PLOT }}>
              {v.toLocaleString(locale())}
            </span>
          ))}
        </div>
        <div className="relative flex-1" style={{ height: PLOT }}>
          {ticks.map((v) => (
            <div
              key={v}
              className={clsx(
                "absolute inset-x-0 border-t",
                v ? "border-slate-100 dark:border-slate-800" : "border-slate-300 dark:border-slate-700",
              )}
              style={{ bottom: (v / top) * PLOT }}
            />
          ))}
          <div className="absolute inset-0 flex gap-[3px]" onMouseLeave={() => setHover(null)}>
            {weeks.map((w, i) => (
              <div key={i} className="relative flex flex-1 items-end justify-center" onMouseEnter={() => setHover(i)}>
                {hover === i && (
                  <div
                    className={clsx(
                      "pointer-events-none absolute z-10 rounded-md bg-slate-900 px-2 py-1 text-xs whitespace-nowrap text-white shadow-lg dark:bg-slate-100 dark:text-slate-900",
                      i < 6 ? "left-0" : i > 46 ? "right-0" : "left-1/2 -translate-x-1/2",
                    )}
                    style={{ bottom: (w.n / top) * PLOT + 6 }}
                  >
                    {t(i === weeks.length - 1 ? "dashboard.weekly.thisWeekCards" : "dashboard.weekly.weekCards", {
                      count: w.n,
                      range: range(w),
                    })}
                  </div>
                )}
                {w.n > 0 && (
                  <div
                    className={clsx("w-full max-w-6 rounded-t", hover === i ? "bg-accent-hover" : "bg-accent")}
                    style={{ height: Math.max(2, (w.n / top) * PLOT) }}
                  />
                )}
              </div>
            ))}
          </div>
        </div>
      </div>
      <div className="mt-1.5 flex gap-[3px] pl-10 text-xs text-slate-600 dark:text-slate-400" aria-hidden>
        {weeks.map((w, i) => (
          <div key={i} className="relative h-4 flex-1">
            {w.month && (
              <span className="absolute left-0 whitespace-nowrap">
                {w.month.toLocaleDateString(locale(), { month: "short" })}
              </span>
            )}
          </div>
        ))}
      </div>
      <table className="sr-only">
        <caption>{t("dashboard.activity")}</caption>
        <tbody>
          {weeks.map((w, i) => (
            <tr key={i}>
              <th scope="row">{range(w)}</th>
              <td>{w.n.toLocaleString(locale())}</td>
            </tr>
          ))}
        </tbody>
      </table>
    </div>
  );
}

/** Everything analysed so far, across the local sessions. */
function Totals({ sessions, calls }: { sessions: Session[]; calls: number }) {
  const t = useT();
  const sum = (f: (s: Session) => number) => sessions.reduce((n, s) => n + f(s), 0);
  const tiles: [string, string | string[], string?][] = [
    [
      t("dashboard.totals.cards"),
      sum((s) => s.counts.done).toLocaleString(locale()),
      t("dashboard.totals.inSessions", { count: sessions.length }),
    ],
    [
      t("dashboard.totals.totalValue"),
      amountLines(addMoney(sessions.map((s) => s.counts.values))),
      t("dashboard.totals.totalValueSub"),
    ],
    [
      t("dashboard.totals.toReview"),
      sum((s) => s.counts.toReview).toLocaleString(locale()),
      t("dashboard.totals.toReviewSub"),
    ],
    [t("dashboard.totals.apiCalls"), calls.toLocaleString(locale()), t("dashboard.totals.apiCallsSub")],
  ];
  return (
    <div className="grid grid-cols-4 gap-5">
      {tiles.map(([label, value, sub]) => (
        <div key={label} className="card px-5 py-4">
          <div className="text-xs font-medium text-faint">{label}</div>
          <div className="mt-1 text-2xl font-semibold tabular-nums">
            {/* Totals in more currencies: each on a line of its own, never broken in the middle. */}
            {typeof value === "string"
              ? value
              : value.map((v) => (
                  <span key={v} className="block whitespace-nowrap">
                    {v}
                  </span>
                ))}
          </div>
          {sub && <div className="text-xs text-faint">{sub}</div>}
        </div>
      ))}
    </div>
  );
}

/** What is waiting for the user: running and interrupted sessions, cards to review, failures, a missing token. */
function Attention({
  settings,
  sessions,
  onResume,
}: {
  settings: SettingsView;
  sessions: Session[];
  onResume: (id: string) => void;
}) {
  const t = useT();
  const rows: ReactNode[] = [];
  if (!settings.tokenSet && settings.engine === "ximilar")
    rows.push(
      <AttentionRow key="token" icon={KeyRound} text={t("dashboard.attention.noToken")}>
        <Link to="/settings" className="btn">
          {t("dashboard.attention.openSettings")}
        </Link>
      </AttentionRow>,
    );
  for (const s of sessions) {
    const c = s.counts;
    const notes = [
      s.status === "running" && t("dashboard.attention.analysing", { done: c.done + c.errors, total: c.total }),
      s.status === "paused" && t("dashboard.attention.paused"),
      c.toReview > 0 && t("dashboard.attention.toReview", { count: c.toReview }),
      c.errors > 0 && t("dashboard.attention.failed", { count: c.errors }),
      s.syncError && t("dashboard.attention.syncFailed"),
      s.ebayError && t("dashboard.attention.ebayStopped"),
    ].filter(Boolean);
    if (!notes.length) continue;
    const filter = c.toReview > 0 ? "?filter=review" : c.errors > 0 ? "?filter=failed" : "";
    rows.push(
      <AttentionRow key={s.id} icon={SOURCE_ICONS[s.sourceKind]} title={s.name} text={notes.join(" · ")}>
        {s.status === "paused" && (
          <button className="btn" onClick={() => onResume(s.id)}>
            <Play className="h-4 w-4" /> {t("dashboard.attention.resume")}
          </button>
        )}
        <Link to={`/sessions/${s.id}${filter}`} className="btn">
          {c.toReview > 0 ? t("dashboard.attention.review") : t("dashboard.attention.open")}
        </Link>
      </AttentionRow>,
    );
  }
  if (!rows.length) return null;
  return (
    <Card title={t("dashboard.attention.title")}>
      <ul className="-mx-2 max-h-72 overflow-y-auto">{rows.slice(0, 8)}</ul>
    </Card>
  );
}

function AttentionRow({
  icon: Icon,
  title,
  text,
  children,
}: {
  icon: typeof AlertTriangle;
  title?: string;
  text: string;
  children: ReactNode;
}) {
  return (
    <li className="flex items-center gap-3 rounded-md px-2 py-2">
      <span className="flex h-8 w-8 shrink-0 items-center justify-center rounded-md bg-amber-50 text-amber-700 dark:text-amber-400 dark:bg-amber-950/40">
        <Icon className="h-4 w-4" />
      </span>
      <span className="min-w-0 flex-1">
        {title && <span className="block truncate text-sm font-medium">{title}</span>}
        <span className="block text-xs text-faint">{text}</span>
      </span>
      <span className="flex shrink-0 gap-2">{children}</span>
    </li>
  );
}

function Defaults({ settings }: { settings: SettingsView }) {
  const t = useT();
  const game =
    GAME_LABELS[settings.defaultSubcategory] ?? (settings.defaultSubcategory || t("dashboard.defaults.anyGame"));
  const task = settings.defaultTask;
  const cardsFrom: [string, string] = [
    t("dashboard.defaults.cardsFrom"),
    settings.defaultSources.map((s) => sourceLabels()[s]).join(", ") || sourceLabels().folder,
  ];
  const by = engineOf({ task, engine: settings.engine });
  const engine = by === "local" ? t("dashboard.defaults.localModel") : engineLabels()[by];
  const crops: [string, string] = [
    t("dashboard.defaults.crops"),
    settings.defaultSaveCrops ? t("common.on") : t("common.off"),
  ];
  const rows: [string, string][] =
    task === "crop"
      ? [[t("dashboard.defaults.task"), taskLabels().crop], cardsFrom]
      : task !== "identify"
        ? [
            [t("dashboard.defaults.task"), taskLabels()[task]],
            cardsFrom,
            [t("dashboard.defaults.gradeWith"), engine],
            crops,
          ]
        : [
            [t("dashboard.defaults.identifyAs"), idModeLabels()[settings.defaultIdMode]],
            ...(settings.defaultIdMode === "tcg" ? ([[t("dashboard.defaults.game"), game]] as [string, string][]) : []),
            [t("dashboard.defaults.grading"), gradingLabels()[settings.defaultGrading]],
            [t("dashboard.defaults.prices"), settings.priceStats ? t("common.on") : t("common.off")],
            cardsFrom,
            [t("dashboard.defaults.identifyWith"), engine],
            crops,
          ];
  return (
    <div>
      <dl className="grid grid-cols-[auto_1fr] gap-x-4 gap-y-2 text-sm">
        {rows.map(([label, value]) => (
          <div key={label} className="contents">
            <dt className="text-faint">{label}</dt>
            <dd className="font-medium">{value}</dd>
          </div>
        ))}
      </dl>
      <Link
        to="/settings"
        className="mt-4 inline-flex items-center gap-1 text-xs font-medium text-accent dark:text-blue-400 hover:underline"
      >
        <Settings2 className="h-3.5 w-3.5" /> {t("dashboard.defaults.change")}
      </Link>
    </div>
  );
}

function LastSessions({ sessions, onNew }: { sessions: Session[]; onNew: () => void }) {
  const t = useT();
  if (!sessions.length)
    return (
      <div className="flex items-center justify-between rounded-lg border border-dashed border-slate-300 p-4 text-sm text-faint dark:border-slate-700">
        {t("dashboard.noSessions")}
        <button className="btn btn-primary" onClick={onNew}>
          <Plus className="h-4 w-4" /> {t("dashboard.newSession")}
        </button>
      </div>
    );
  return (
    <ul className="-mx-2">
      {sessions.map((s) => {
        const Icon = SOURCE_ICONS[s.sourceKind];
        return (
          <li key={s.id}>
            <Link
              to={`/sessions/${s.id}`}
              className="flex items-center gap-3 rounded-md px-2 py-2.5 hover:bg-slate-50 dark:hover:bg-slate-800/60"
            >
              <span className="flex h-8 w-8 shrink-0 items-center justify-center rounded-md bg-slate-100 text-faint dark:bg-slate-800">
                <Icon className="h-4 w-4" />
              </span>
              <span className="min-w-0 flex-1">
                <span className="block truncate font-medium">{s.name}</span>
                <span className="block text-xs text-faint">
                  {sourceLabels()[s.sourceKind]} · {dateTime(s.createdAt)}
                </span>
              </span>
              <span className="text-sm text-faint tabular-nums">
                {t("dashboard.sessionCards", { done: s.counts.done, count: s.counts.total })}
              </span>
              <span className="min-w-20 text-right text-sm font-medium tabular-nums">
                {amountLines(s.counts.values).map((v) => (
                  <span key={v} className="block whitespace-nowrap">
                    {v}
                  </span>
                ))}
              </span>
              <StatusChip status={s.status} />
            </Link>
          </li>
        );
      })}
    </ul>
  );
}
