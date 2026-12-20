import { openFile, openLink, ximilarCardsCloudSession } from "../lib/open";
import clsx from "clsx";
import {
  ArrowLeft,
  Bot,
  CircleQuestionMark,
  Check,
  Copy,
  ChevronDown,
  Folder,
  ListPlus,
  Cloud,
  CloudUpload,
  FolderOpen,
  Keyboard,
  MapPin,
  Pause,
  Play,
  RotateCcw,
  RotateCw,
  Search,
  Square,
  Pencil,
  ArrowDownToLine,
  ExternalLink,
  RefreshCw,
  Send,
  Store,
  Tag,
  Trash2,
  Undo2,
  X,
} from "lucide-react";
import { useCallback, useEffect, useMemo, useRef, useState, type ReactNode } from "react";
import { Link, useNavigate, useParams, useSearchParams } from "react-router-dom";
import AddToCardsDialog from "../components/AddToCards";
import BulkEditDialog from "../components/BulkEditDialog";
import DetailPanel from "../components/DetailPanel";
import { knownGame } from "../components/NewSessionDialog";
import { ebayJobLabels, EbayPublishDialog, EbaySection } from "../components/Ebay";
import {
  CardStock,
  CollectionDialog,
  groupByName,
  LabelDialog,
  SoldDialog,
  useInventory,
} from "../components/Inventory";
import Menu from "../components/Menu";
import { ErrorNote } from "../components/Modal";
import { ConfirmDialog, useSessionActions } from "../components/SessionActions";
import ProgressBar from "../components/ProgressBar";
import SessionTable from "../components/SessionTable";
import StatusChip, { Tokens } from "../components/StatusChip";
import Tip from "../components/Tip";
import { toast, toastError, turnUpright } from "../components/Toast";
import {
  api,
  errorText,
  onEbayProgress,
  onItemUpdated,
  onSessionDeleted,
  onSessionUpdated,
  type EbayProgress,
  type ItemDetail,
  type ItemSummary,
  type Session,
} from "../lib/api";
import {
  filterRows,
  rowFromItem,
  sortRows,
  viewFromItem,
  type RowFilter,
  type Sort,
  type SortKey,
} from "../lib/cardview";
import {
  dateTime,
  duration,
  engineNameIn,
  eta,
  agentOf,
  cropEngineOf,
  writesTitlesOf,
  cropsOf,
  gradedByAgent,
  gradeEngineOf,
  gradingOf,
  idModeLabels,
  amounts,
  agentTasksOf,
  pricedByAgent,
  pricesOf,
  sourceLabels,
  taskLabels,
} from "../lib/format";
import { rich, useT } from "../i18n";
import { ebaySite as siteName } from "../lib/ebaySites";
import { SEARCH_FIELD, useShortcuts } from "../lib/shortcuts";

export default function SessionPage() {
  const { id = "" } = useParams();
  return <SessionView key={id} id={id} />;
}

function SessionView({ id }: { id: string }) {
  const t = useT();
  const navigate = useNavigate();
  const [session, setSession] = useState<Session | null>(null);
  const [items, setItems] = useState<ItemSummary[]>([]);
  const [selected, setSelected] = useState<string | null>(null);
  const [detail, setDetail] = useState<ItemDetail | null>(null);
  // eBay listings can be searched from a card (a keyset, or EBAY_APP_ID).
  const [ebaySearch, setEbaySearch] = useState(false);
  /** The eBay site a card's search starts on (Settings › Selling). */
  const [ebaySite, setEbaySite] = useState("EBAY_US");
  /** The widths the table's columns were dragged to: every session's table has the same. */
  const [widths, setWidths] = useState<Record<string, number>>({});
  const resize = (next: Record<string, number>) => {
    setWidths(next);
    api.saveColumnWidths("session", next).catch(toastError);
  };
  useEffect(() => {
    api
      .getSettings()
      .then((s) => {
        setEbaySearch(s.ebaySearch);
        setEbaySite(s.ebay.searchMarketplace || "EBAY_US");
        setWidths(s.columnWidths?.session ?? {});
      })
      .catch(() => {});
  }, []);

  const [fresh, setFresh] = useState<Set<string>>(new Set());
  const [follow, setFollow] = useState(true);
  const [error, setError] = useState<string | null>(null);
  const actions = useSessionActions({ onDeleted: () => navigate("/sessions") });
  const [secondsLeft, setSecondsLeft] = useState<number | null>(null);
  const [ebayJob, setEbayJob] = useState<EbayProgress | null>(null);
  /** Cards to publish (all drafts: null), awaiting confirmation; `scheduled`: one to give another start. */
  const [publishing, setPublishing] = useState<{
    ids: number[] | null;
    count: number;
    scheduled?: string | null;
  } | null>(null);
  const [params] = useSearchParams();
  const [filter, setFilterState] = useState<RowFilter>(() => {
    const f = params.get("filter");
    return f === "review" || f === "failed" || f === "corrected" || f === "agent" ? f : "all";
  });
  const [query, setQueryState] = useState("");
  const [sort, setSort] = useState<Sort | null>(null);
  /** Cards ticked for a bulk action, and the last one ticked (Shift extends from it). */
  const [checked, setChecked] = useState<Set<string>>(new Set());
  const anchor = useRef<string | null>(null);
  /** Cards to delete, or to give a location, awaiting the dialog. */
  const [deleting, setDeleting] = useState<number[] | null>(null);
  const [locating, setLocating] = useState<number[] | null>(null);
  /** The ticked cards being moved into a collection, or marked sold. */
  const [collecting, setCollecting] = useState<number[] | null>(null);
  const [selling, setSelling] = useState<ItemSummary[] | null>(null);
  const [inventory] = useInventory();
  const showHelp = useShortcuts((s) => s.showHelp);
  /** The ticked cards prices or grading are being added to. */
  const [adding, setAdding] = useState<number[] | null>(null);
  /** The ticked cards a text is being added to (their titles, or a field). */
  const [editing, setEditing] = useState<number[] | null>(null);
  const samples = useRef<[number, number][]>([]);
  const selectedRef = useRef<string | null>(null);
  /** A card's detail that took a while to come (an eBay search): shown only if the card is still the open one. */
  const showDetail = (d: ItemDetail) => {
    if (String(d.id) === selectedRef.current) setDetail(d);
  };
  useEffect(() => {
    selectedRef.current = selected;
  }, [selected]);

  useEffect(() => {
    api
      .getSession(id)
      .then((s) => {
        setSession(s);
        // Listings may have sold since: read them back (eBay limits how often).
        const { ebayListed, ebayScheduled, ebayDrafts } = s.counts;
        if (ebayListed + ebayScheduled + ebayDrafts > 0) api.ebayRefresh(id).catch(() => {});
      })
      .catch((e) => setError(errorText(e)));
    api.ebayJob(id).then((job) => setEbayJob(job?.running ? job : null));
    api
      .listItems(id)
      .then(setItems)
      .catch((e) => setError(errorText(e)));

    const unSession = onSessionUpdated((s) => {
      if (s.id !== id) return;
      setSession(s);
      const processed = s.counts.done + s.counts.errors + s.counts.grading;
      const now = Date.now();
      if (s.status === "running") {
        samples.current = [...samples.current.filter(([at]) => now - at < 90_000), [now, processed]];
        setSecondsLeft(eta(samples.current, s.counts.queued + s.counts.inProgress));
      } else {
        samples.current = [];
        setSecondsLeft(null);
      }
    });
    const unItem = onItemUpdated((item) => {
      if (item.sessionId !== id) return;
      setItems((list) => {
        const i = list.findIndex((x) => x.id === item.id);
        if (i < 0) {
          const key = String(item.id);
          setFresh((f) => new Set(f).add(key));
          setTimeout(
            () =>
              setFresh((f) => {
                const n = new Set(f);
                n.delete(key);
                return n;
              }),
            1500,
          );
          return [...list, item].sort((a, b) => a.seq - b.seq);
        }
        const next = [...list];
        next[i] = item;
        return next;
      });
      if (String(item.id) === selectedRef.current) api.getItem(item.id).then(setDetail);
    });
    const unEbay = onEbayProgress((p) => {
      if (p.sessionId === id) setEbayJob(p.running ? p : null);
    });
    // Deleted elsewhere (an agent): nothing left to show here.
    const unDeleted = onSessionDeleted((deleted) => {
      if (deleted === id) navigate("/sessions");
    });
    return () => {
      void unSession.then((f) => f());
      void unItem.then((f) => f());
      void unEbay.then((f) => f());
      void unDeleted.then((f) => f());
    };
  }, [id, navigate]);

  const select = useCallback((key: string) => {
    setSelected(key);
    setFollow(false);
    api
      .getItem(Number(key))
      .then(setDetail)
      .catch((e) => setError(errorText(e)));
  }, []);

  /** Analyses cards again: the given ones, else every failed one. No new card comes, so the list stays where it is
   * instead of following the run to its end. */
  const analyseAgain = (itemIds?: number[]) => {
    setFollow(false);
    return api.retryItems(id, itemIds).then(() => api.runSession(id, false));
  };

  const rows = useMemo(() => items.map(rowFromItem), [items]);
  const shown = useMemo(() => sortRows(filterRows(rows, filter, query), sort), [rows, filter, query, sort]);
  const tally = useMemo(
    () => ({
      review: rows.filter((r) => r.toReview).length,
      failed: rows.filter((r) => r.status === "error").length,
      corrected: rows.filter((r) => r.picked || r.edited).length,
      agent: rows.filter((r) => r.byAgent).length,
      // An identified card in "grading" waits for the stage it owes, or for its async jobs when it owes none.
      pricing: rows.filter((r) => r.status === "grading" && r.stage === "price").length,
      inCrop: rows.filter((r) => r.status === "grading" && r.stage === "crop").length,
      jobs: rows.filter((r) => r.status === "grading" && r.stage !== "price" && r.stage !== "crop").length,
    }),
    [rows],
  );
  // Bulk actions act on the ticked cards that are shown: a ticked card that a filter or the search hides now (e.g.
  // accepted under "To review") is neither counted nor acted on.
  const checkedRows = shown.filter((r) => checked.has(r.key));
  const checkedIds = checkedRows.map((r) => Number(r.key));
  // ...and are forgotten when the filter or the search changes, so they don't come back ticked later.
  const forgetHidden = () => {
    if (checkedRows.length < checked.size) setChecked(new Set(checkedRows.map((r) => r.key)));
  };
  const setFilter = (f: RowFilter) => {
    setFilterState(f);
    forgetHidden();
  };
  const setQuery = (q: string) => {
    setQueryState(q);
    forgetHidden();
  };

  const onSort = (key: SortKey) =>
    setSort((s) =>
      s?.key !== key ? { key, desc: key === "price" || key === "grade" } : s.desc ? null : { key, desc: true },
    );

  const onCheck = (key: string, range: boolean) => {
    const next = new Set(checkedRows.map((r) => r.key));
    const from = shown.findIndex((r) => r.key === anchor.current);
    const to = shown.findIndex((r) => r.key === key);
    if (range && from >= 0 && to >= 0) {
      const on = !checked.has(key);
      for (const r of shown.slice(Math.min(from, to), Math.max(from, to) + 1)) {
        if (on) next.add(r.key);
        else next.delete(r.key);
      }
    } else if (next.has(key)) next.delete(key);
    else next.add(key);
    anchor.current = key;
    setChecked(next);
  };
  const allShownChecked = shown.length > 0 && shown.every((r) => checked.has(r.key));
  const onCheckAll = () => setChecked(allShownChecked ? new Set() : new Set(shown.map((r) => r.key)));

  /** Accepts the matches; one card at a time moves on to the next card. */
  const accept = (ids: number[]) => {
    const i = shown.findIndex((r) => r.key === selected);
    const next = ids.length === 1 && String(ids[0]) === selected ? shown[i + 1]?.key : undefined;
    api
      .reviewItems(id, ids)
      .then((n) => {
        if (ids.length > 1) toast(t("session.toast.accepted", { count: n }));
        if (next) select(next);
      })
      .catch(toastError);
  };

  const deleted = (ids: number[]) => {
    const gone = new Set(ids);
    setItems((list) => list.filter((i) => !gone.has(i.id)));
    setChecked(new Set());
    if (selected && gone.has(Number(selected))) {
      setSelected(null);
      setDetail(null);
    }
  };

  const at = shown.findIndex((r) => r.key === selected);
  const step = (d: number) => {
    const r = shown[at + d];
    return r ? () => select(r.key) : undefined;
  };
  // Auto mode reads slab labels it sees even when the session didn't ask for them.
  const showSlab = session?.options.slab === true || session?.idMode === "slab" || rows.some((r) => r.slab);
  const act = (f: () => Promise<unknown>) => {
    setError(null);
    f().catch((e) => setError(errorText(e)));
  };

  if (!session) {
    return <div className="p-6">{error ? <ErrorNote>{error}</ErrorNote> : null}</div>;
  }

  const { counts, status } = session;
  const running = status === "running";
  const active = running || status === "paused";
  // Grade-only and crop-only sessions don't identify: no matches to review, sell or sync.
  const identifies = session.options.task === "identify";
  const cropOnly = session.options.task === "crop";
  // Its cards wait for an AI agent connected over MCP: to be identified, priced, graded or cropped.
  const agent = agentOf(session.options);
  const prices = pricesOf(session.options);
  // What grades the cards, when it isn't what identifies them (or, in a grade-only session, Ximilar).
  const gradeEngine = gradeEngineOf(session.options);
  const agentGrades = gradedByAgent(session.options);
  const gradedElsewhere = gradeEngine !== (identifies ? session.options.engine : "ximilar");
  const savesCrops = cropsOf(session.options);
  // The local model or an AI agent finds the cards' corners, and Cardloader cuts them out.
  const cropEngine = cropEngineOf(session.options);
  const agentCrops = savesCrops && cropEngine === "agent";
  // One prompt for everything that is the agent's here: a card goes from one of its tasks to the next.
  const agentTasks = agentTasksOf(session.options);
  const prompt = agentTasks ? t(`session.agentPrompt.${agentTasks}`, { name: session.name, id: session.id }) : "";
  const agentPrompt =
    agent && writesTitlesOf(session.options) ? t("session.agentPrompt.withTitles", { prompt }) : prompt;
  // Ximilar is told what the cards are: badges, instead of the type in the line under the name.
  const ximilarIds = identifies && session.options.engine === "ximilar";
  const game = ximilarIds ? knownGame(session.idMode, session.options.subcategory) : null;
  // A card waiting only for its crop job shows "Cropping", not "Grading".
  const cropping = savesCrops && gradingOf(session.options) === "off";

  return (
    <div className="flex h-full">
      <div className="flex min-w-0 flex-1 flex-col">
        <header className="border-b border-slate-200 px-6 pt-4 pb-3 dark:border-slate-800">
          {/* When the detail panel leaves too little room, the buttons go to their own line. */}
          <div className="flex flex-wrap items-center gap-x-3 gap-y-2">
            <Link to="/sessions" className="btn btn-ghost px-1.5" aria-label={t("session.backToSessions")}>
              <ArrowLeft className="h-4 w-4" />
            </Link>
            <div className="min-w-64 flex-1">
              <div className="flex items-center gap-2">
                <EditableTitle
                  name={session.name}
                  onRename={(name) =>
                    api
                      .renameSession(id, name)
                      .then(setSession)
                      .catch((e) => setError(errorText(e)))
                  }
                />
                <StatusChip status={status} />
                {ximilarIds && (
                  <Tip
                    className="rounded-full bg-yellow-100 px-2 py-0.5 text-2xs font-semibold tracking-wide text-yellow-800 uppercase dark:bg-yellow-950 dark:text-yellow-300"
                    text={idModeLabels()[session.idMode]}
                  >
                    {t(`status.idModeShort.${session.idMode}`)}
                  </Tip>
                )}
                {game && (
                  <span className="rounded-full bg-orange-100 px-2 py-0.5 text-2xs font-medium text-orange-800 dark:bg-orange-950 dark:text-orange-300">
                    {game}
                  </span>
                )}
              </div>
              <p className="mt-0.5 flex min-w-0 items-center gap-1.5 overflow-hidden text-xs whitespace-nowrap text-faint">
                <span>{sourceLabels()[session.sourceKind]}</span>
                {session.sourceKind !== "scanner" ? (
                  <button
                    className="flex min-w-0 shrink items-center gap-1 hover:underline"
                    onClick={() => openFile(session.sourceRef)}
                    title={session.sourceRef}
                  >
                    <FolderOpen className="h-3 w-3 shrink-0" /> <span className="truncate">{session.sourceRef}</span>
                  </button>
                ) : (
                  <span className="truncate">{session.sourceRef}</span>
                )}
                {!ximilarIds && (
                  <>
                    <span>·</span>
                    <span>
                      {identifies
                        ? engineNameIn(session.options, session.options.engine)
                        : taskLabels()[session.options.task]}
                    </span>
                  </>
                )}
                {savesCrops && (
                  <button
                    className="flex shrink-0 items-center gap-1 hover:underline"
                    onClick={() => api.cropsFolder(id).then(openFile).catch(toastError)}
                    title={session.options.cropFolder || undefined}
                  >
                    <FolderOpen className="h-3 w-3" /> {t("session.actions.showCrops")}
                  </button>
                )}
                {prices !== "off" && prices !== "ximilar" && (
                  <>
                    <span>·</span>
                    <span>
                      {t("status.stageBy", {
                        stage: t("newSession.tasks.prices"),
                        // eBay's listings: on which site, when the session says.
                        by:
                          prices === "ebay" && session.options.ebaySite
                            ? siteName(session.options.ebaySite)
                            : t(`status.prices.${prices}`),
                      })}
                    </span>
                  </>
                )}
                {(identifies || session.options.task === "grade") && gradingOf(session.options) !== "off" && (
                  <>
                    <span>·</span>
                    <span>
                      {t("session.grading", { mode: t(`status.gradingShort.${gradingOf(session.options)}`) })}
                    </span>
                  </>
                )}
                {gradingOf(session.options) !== "off" && gradedElsewhere && (
                  <>
                    <span>·</span>
                    <span>
                      {t("status.stageBy", {
                        stage: t("newSession.tasks.grade"),
                        by: engineNameIn(session.options, gradeEngine),
                      })}
                    </span>
                  </>
                )}
                {savesCrops && cropEngine !== "ximilar" && (
                  <>
                    <span>·</span>
                    <span>
                      {t("status.stageBy", {
                        stage: t("newSession.tasks.crop"),
                        by: engineNameIn(session.options, cropEngine),
                      })}
                    </span>
                  </>
                )}
                <span>·</span>
                <span>{t("session.created", { date: dateTime(session.createdAt) })}</span>
              </p>
            </div>
            <div className="ml-auto flex shrink-0 items-center gap-2">
              {running && (
                <button className="btn" onClick={() => act(() => api.pauseSession(id))}>
                  <Pause className="h-4 w-4" /> {t("session.pause")}
                </button>
              )}
              {status === "paused" && (
                <button className="btn btn-primary" onClick={() => act(() => api.runSession(id))}>
                  <Play className="h-4 w-4" /> {t("session.resume")}
                </button>
              )}
              {active && (
                <button className="btn" onClick={() => act(() => api.stopSession(id))}>
                  <Square className="h-4 w-4" /> {t("session.stop")}
                </button>
              )}
              {!active && (
                <button className="btn btn-primary" onClick={() => act(() => api.runSession(id))}>
                  <Play className="h-4 w-4" />{" "}
                  {status === "draft"
                    ? t("session.run")
                    : session.sourceKind === "scanner"
                      ? t("session.scanMore")
                      : t("session.runAgain")}
                </button>
              )}
              {!active && counts.errors > 0 && (
                <button className="btn" onClick={() => act(() => analyseAgain())}>
                  <RotateCcw className="h-4 w-4" /> {t("session.retryFailed", { count: counts.errors })}
                </button>
              )}
              {identifies && !active && counts.done > 0 && (counts.synced < counts.done || session.syncError) && (
                <button className="btn" onClick={() => act(() => api.syncSession(id))} title={t("session.uploadTitle")}>
                  <CloudUpload className="h-4 w-4" /> {t("session.upload")}
                </button>
              )}
              {!active && counts.ebayDrafts > 0 && (
                <button
                  className="btn"
                  disabled={!!ebayJob}
                  onClick={() => setPublishing({ ids: null, count: counts.ebayDrafts })}
                  title={t("session.publishOnEbayTitle")}
                >
                  <Send className="h-4 w-4" /> {t("session.publishOnEbay")}
                </button>
              )}
              {identifies && (
                <Menu items={actions.sellMenu(session)} label={t("session.sellMenu")}>
                  <Store className="h-4 w-4" /> {t("session.sellExport")}{" "}
                  <ChevronDown className="h-3.5 w-3.5 opacity-60" />
                </Menu>
              )}
              <Menu items={actions.menu(session, { sell: false })} label={t("session.sessionActions")} />
            </div>
          </div>

          <div className="mt-3">
            <ProgressBar counts={counts} active={running} />
            <div className="mt-1.5 flex flex-wrap items-center gap-x-4 gap-y-1 text-xs text-faint">
              <span>
                {rich(t("session.progress.analysed", { done: counts.done, total: counts.total }), {
                  b: (s) => <b className="text-slate-800 tabular-nums dark:text-slate-100">{s}</b>,
                })}
              </span>
              {counts.inProgress > 0 && (
                <span className="text-accent dark:text-blue-400">
                  {agent || (agentGrades && !identifies) || (agentCrops && cropOnly)
                    ? t("session.progress.waitingForAgent", { count: counts.inProgress })
                    : t("session.progress.inProgress", { count: counts.inProgress })}
                </span>
              )}
              {tally.pricing > 0 && (
                <span className="text-violet-600">{t("session.progress.pricing", { count: tally.pricing })}</span>
              )}
              {!cropping && tally.jobs > 0 && (
                <span className="text-violet-600">{t("session.progress.grading", { count: tally.jobs })}</span>
              )}
              {tally.inCrop + (cropping ? tally.jobs : 0) > 0 && (
                <span className="text-violet-600">
                  {t("session.progress.cropping", { count: tally.inCrop + (cropping ? tally.jobs : 0) })}
                </span>
              )}
              {counts.errors > 0 && (
                <span className="text-red-600 dark:text-red-400">
                  {t("session.progress.failed", { count: counts.errors })}
                </span>
              )}
              {counts.queued > 0 && <span>{t("session.progress.queued", { count: counts.queued })}</span>}
              {running && secondsLeft != null && (
                <span>{t("session.progress.left", { time: duration(secondsLeft) })}</span>
              )}
              {counts.values.some((m) => m.total > 0) && (
                <span>{t("session.progress.totalValue", { price: amounts(counts.values) })}</span>
              )}
              {counts.calls > 0 && (
                <Tip text={t("session.progress.apiCallsTitle")}>
                  {t("session.progress.apiCalls", { count: counts.calls })}
                </Tip>
              )}
              {!!(counts.inputTokens || counts.outputTokens) && (
                <Tokens input={counts.inputTokens ?? 0} output={counts.outputTokens ?? 0} />
              )}
              <span className="flex-1" />
              {(session.remoteSessionId || session.options.syncRemote) && (
                <span
                  className={clsx("flex items-center gap-1", session.syncError && "text-amber-700 dark:text-amber-400")}
                  title={session.syncError ?? undefined}
                >
                  <Cloud className="h-3.5 w-3.5" />
                  {session.syncError
                    ? t("session.cloud.notSynced")
                    : session.remoteSessionId
                      ? t("session.cloud.synced", { count: counts.synced })
                      : t("session.cloud.waiting")}
                  {session.remoteSessionId && (
                    <Link
                      to={`/remote/${session.remoteSessionId}`}
                      className="ml-1 text-accent dark:text-blue-400 hover:underline"
                    >
                      {t("session.cloud.open")}
                    </Link>
                  )}
                  {session.remoteSessionId && (
                    <>
                      <span aria-hidden>·</span>
                      <button
                        className="inline-flex items-center gap-0.5 text-accent hover:underline dark:text-blue-400"
                        title={t("sessions.ximilarApp.viewTitle")}
                        onClick={() => openLink(ximilarCardsCloudSession(session.remoteSessionId!, "session"))}
                      >
                        {t("sessions.ximilarApp.view")} <ExternalLink className="h-3 w-3" />
                      </button>
                    </>
                  )}
                </span>
              )}
              <EbayStatus session={session} job={ebayJob} />
              <button
                className={clsx(
                  "flex items-center gap-1",
                  follow ? "text-accent dark:text-blue-400" : "hover:text-slate-700",
                )}
                onClick={() => setFollow((f) => !f)}
                title={t("session.followTitle")}
              >
                <ArrowDownToLine className="h-3.5 w-3.5" /> {t("session.follow")}
              </button>
            </div>
            {session.error && (
              <div className="mt-2">
                <ErrorNote>{session.error}</ErrorNote>
              </div>
            )}
            {agent && active && counts.inProgress > 0 && (
              <AgentBanner prompt={agentPrompt}>
                {rich(t("session.agentWaiting", { count: counts.inProgress, prompt: agentPrompt }), {
                  b: (s) => <b>{s}</b>,
                })}
              </AgentBanner>
            )}
            {pricedByAgent(prices) && active && counts.pricing > 0 && (
              <AgentBanner prompt={agentPrompt}>
                {rich(t("session.agentPricing", { count: counts.pricing, prompt: agentPrompt }), {
                  b: (s) => <b>{s}</b>,
                })}
              </AgentBanner>
            )}
            {agentGrades && active && counts.gradeStage > 0 && (
              <AgentBanner prompt={agentPrompt}>
                {rich(t("session.agentGrading", { count: counts.gradeStage, prompt: agentPrompt }), {
                  b: (s) => <b>{s}</b>,
                })}
              </AgentBanner>
            )}
            {agentCrops && active && counts.cropping > 0 && (
              <AgentBanner prompt={agentPrompt}>
                {rich(t("session.agentCropping", { count: counts.cropping, prompt: agentPrompt }), {
                  b: (s) => <b>{s}</b>,
                })}
              </AgentBanner>
            )}
            {session.syncError && !running && (
              <Warning
                text={`Cards Cloud: ${session.syncError}`}
                action={t("session.tryAgain")}
                onAction={() => act(() => api.syncSession(id))}
              />
            )}
            {session.ebayError && !ebayJob && (
              <Warning
                text={`eBay: ${session.ebayError}`}
                action={t("session.checkAgain")}
                onAction={() => act(() => api.ebayRefresh(id, true))}
              />
            )}
            {error && (
              <div className="mt-2">
                <ErrorNote>{error}</ErrorNote>
              </div>
            )}
          </div>
        </header>

        {rows.length > 0 &&
          (checkedRows.length > 0 ? (
            <div className="flex flex-wrap items-center gap-2 border-b border-slate-200 bg-accent/5 px-4 py-2 text-sm dark:border-slate-800 dark:bg-accent/10">
              <span className="font-medium">{t("session.bulk.selected", { count: checkedRows.length })}</span>
              <span className="flex-1" />
              {/* Accept and Unaccept share the first place: a card shows the one it can do. */}
              {identifies && checkedRows.some((r) => !r.reviewed || r.byAgent) && (
                <button
                  className="btn px-2 py-1 text-xs"
                  onClick={() => accept(checkedIds)}
                  title={t("session.bulk.acceptTitle")}
                >
                  <Check className="h-3.5 w-3.5" /> {t("session.bulk.accept")}
                </button>
              )}
              {identifies && checkedRows.some((r) => r.accepted) && (
                <button
                  className="btn px-2 py-1 text-xs"
                  onClick={() =>
                    api
                      .reviewItems(id, checkedIds, false)
                      .then((n) => toast(t("session.toast.unaccepted", { count: n })))
                      .catch(toastError)
                  }
                  title={t("session.bulk.unacceptTitle")}
                >
                  <Undo2 className="h-3.5 w-3.5" /> {t("session.bulk.unaccept")}
                </button>
              )}
              {identifies && (
                <button
                  className="btn px-2 py-1 text-xs"
                  onClick={() => setEditing(checkedIds)}
                  title={t("titles.bulk.buttonTitle")}
                >
                  <Pencil className="h-3.5 w-3.5" /> {t("titles.bulk.button")}
                </button>
              )}
              <button className="btn px-2 py-1 text-xs" onClick={() => setLocating(checkedIds)}>
                <MapPin className="h-3.5 w-3.5" /> {t("session.bulk.setLocation")}
              </button>
              {identifies && (
                <button className="btn px-2 py-1 text-xs" onClick={() => setCollecting(checkedIds)}>
                  <Folder className="h-3.5 w-3.5" /> {t("inventory.collection.set")}
                </button>
              )}
              {identifies && checkedRows.some((r) => !r.sold) && (
                <button
                  className="btn px-2 py-1 text-xs"
                  onClick={() => setSelling(items.filter((i) => checkedIds.includes(i.id) && !i.sold))}
                >
                  <Tag className="h-3.5 w-3.5" /> {t("inventory.sold.mark")}
                </button>
              )}
              {identifies && checkedRows.some((r) => r.sold) && (
                <button
                  className="btn px-2 py-1 text-xs"
                  onClick={() =>
                    api
                      .restockItems(checkedRows.filter((r) => r.sold).map((r) => Number(r.key)))
                      .then((n) => {
                        setChecked(new Set());
                        toast(t("inventory.sold.restocked", { count: n }));
                      })
                      .catch(toastError)
                  }
                >
                  <Undo2 className="h-3.5 w-3.5" /> {t("inventory.sold.restock")}
                </button>
              )}
              {identifies && (
                <button
                  className="btn px-2 py-1 text-xs"
                  onClick={() => turnUpright(checkedIds)}
                  title={t("session.bulk.turnUprightTitle")}
                >
                  <RotateCw className="h-3.5 w-3.5" /> {t("session.bulk.turnUpright")}
                </button>
              )}
              {identifies && (
                <button
                  className="btn px-2 py-1 text-xs"
                  disabled={active}
                  title={active ? t("session.bulk.waitUntilFinished") : t("session.addTo.menuTitle")}
                  onClick={() => setAdding(checkedIds)}
                >
                  <ListPlus className="h-3.5 w-3.5" /> {t("session.addTo.bulk")}
                </button>
              )}
              <button
                className="btn px-2 py-1 text-xs"
                disabled={active}
                title={active ? t("session.bulk.waitUntilFinished") : t("session.bulk.analyseAgainTitle")}
                onClick={() => act(() => analyseAgain(checkedIds).then(() => setChecked(new Set())))}
              >
                <RotateCcw className="h-3.5 w-3.5" /> {t("session.bulk.analyseAgain")}
              </button>
              <button
                className="btn px-2 py-1 text-xs text-red-600 dark:text-red-400"
                disabled={active}
                title={active ? t("session.bulk.stopToDelete") : undefined}
                onClick={() => setDeleting(checkedIds)}
              >
                <Trash2 className="h-3.5 w-3.5" /> {t("session.bulk.delete")}
              </button>
              <button
                className="btn btn-ghost px-1.5"
                onClick={() => setChecked(new Set())}
                aria-label={t("session.bulk.clear")}
              >
                <X className="h-4 w-4" />
              </button>
            </div>
          ) : (
            <div className="flex items-center gap-1.5 border-b border-slate-200 px-4 py-2 dark:border-slate-800">
              <Chip on={filter === "all"} onClick={() => setFilter("all")}>
                {t("session.filter.all", { count: rows.length })}
              </Chip>
              {identifies && (
                <Chip on={filter === "review"} onClick={() => setFilter("review")} disabled={!tally.review}>
                  <CircleQuestionMark className="h-3.5 w-3.5" /> {t("session.filter.review", { count: tally.review })}
                </Chip>
              )}
              <Chip on={filter === "failed"} onClick={() => setFilter("failed")} disabled={!tally.failed}>
                {t("session.filter.failed", { count: tally.failed })}
              </Chip>
              {identifies && (
                <Chip on={filter === "corrected"} onClick={() => setFilter("corrected")} disabled={!tally.corrected}>
                  {t("session.filter.corrected", { count: tally.corrected })}
                </Chip>
              )}
              {(tally.agent > 0 || filter === "agent") && (
                <Chip on={filter === "agent"} onClick={() => setFilter("agent")} disabled={!tally.agent}>
                  <Bot className="h-3.5 w-3.5" /> {t("session.filter.agent", { count: tally.agent })}
                </Chip>
              )}
              {filter === "review" && shown.length > 0 && (
                <button
                  className="btn ml-1 px-2 py-0.5 text-xs"
                  onClick={() => accept(shown.map((r) => Number(r.key)))}
                  title={t("session.filter.acceptAllTitle")}
                >
                  <Check className="h-3 w-3" /> {t("session.filter.acceptAll", { count: shown.length })}
                </button>
              )}
              {filter === "agent" && shown.length > 0 && (
                <button
                  className="btn ml-1 px-2 py-0.5 text-xs"
                  onClick={() => accept(shown.map((r) => Number(r.key)))}
                  title={t("session.filter.confirmAllTitle")}
                >
                  <Check className="h-3 w-3" /> {t("session.filter.confirmAll", { count: shown.length })}
                </button>
              )}
              <span className="flex-1" />
              <label className="relative">
                <Search className="pointer-events-none absolute top-1/2 left-2 h-3.5 w-3.5 -translate-y-1/2 text-icon" />
                <input
                  className="input w-52 py-1 pl-7 text-sm"
                  placeholder={t("session.filter.find")}
                  {...SEARCH_FIELD}
                  value={query}
                  onChange={(e) => setQuery(e.target.value)}
                  onKeyDown={(e) => e.key === "Escape" && setQuery("")}
                  aria-label={t("session.filter.findLabel")}
                />
              </label>
              <button
                className="btn btn-ghost px-1.5"
                onClick={() => showHelp(true)}
                title={t("session.keys.title")}
                aria-label={t("session.keys.title")}
              >
                <Keyboard className="h-4 w-4" />
              </button>
            </div>
          ))}

        <div className="min-h-0 flex-1">
          {shown.length > 0 ? (
            <SessionTable
              rows={shown}
              selected={selected}
              onSelect={select}
              fresh={fresh}
              follow={follow && running && filter === "all" && !sort && !query}
              showSlab={showSlab}
              widths={widths}
              onResize={resize}
              cropping={cropping}
              checked={checked}
              onCheck={onCheck}
              onCheckAll={onCheckAll}
              sort={sort}
              onSort={onSort}
            />
          ) : rows.length > 0 ? (
            <div className="flex h-full flex-col items-center justify-center gap-2 text-sm text-faint">
              {filter === "review" && !query ? t("session.empty.nothingToReview") : t("session.empty.noMatch")}
              <button
                className="btn"
                onClick={() => {
                  setFilter("all");
                  setQuery("");
                }}
              >
                {t("session.empty.showAll")}
              </button>
            </div>
          ) : (
            <div className="flex h-full items-center justify-center text-sm text-faint">
              {running ? t("session.empty.waiting") : t("session.empty.noCards")}
            </div>
          )}
        </div>
      </div>

      {detail && selected && (
        <DetailPanel
          // The card's listing title follows the template the session uses.
          key={`${selected} ${session.options.titleTemplate ?? ""}`}
          view={viewFromItem(detail)}
          position={at >= 0 ? t("session.position", { n: at + 1, total: shown.length }) : undefined}
          onPrev={step(-1)}
          onNext={step(1)}
          cropping={cropping}
          extra={
            identifies && detail.idType ? (
              <CardStock card={detail} collections={inventory?.collections ?? []} />
            ) : undefined
          }
          onFindListings={
            ebaySearch && detail.idType && (detail.name || detail.fullName)
              ? (site: string) => api.findEbayListings(detail.id, undefined, site).then(showDetail)
              : undefined
          }
          onKeepListings={detail.market ? (ids) => api.keepEbayListings(detail.id, ids).then(showDetail) : undefined}
          ebaySite={ebaySite}
          onAccept={identifies ? () => accept([detail.id]) : undefined}
          onUnaccept={identifies ? () => api.reviewItems(id, [detail.id], false).catch(toastError) : undefined}
          onEdit={cropOnly ? undefined : (edit) => api.updateItem(detail.id, edit).then(setDetail)}
          listing={identifies && detail.idType && detail.name ? { id: detail.id, rev: detail.updatedAt } : undefined}
          onDelete={active ? undefined : () => setDeleting([detail.id])}
          onTurn={() =>
            api
              .turnItem(detail.id)
              .then((d) => {
                setDetail(d);
                toast(t("session.toast.turned"));
              })
              .catch(toastError)
          }
          onClose={() => {
            setSelected(null);
            setDetail(null);
          }}
          onRetry={detail.status === "error" && !active ? () => act(() => analyseAgain([detail.id])) : undefined}
          ebay={
            detail.ebay && (
              <EbaySection
                listing={detail.ebay}
                busy={!!ebayJob || active}
                onPublish={() =>
                  setPublishing({
                    ids: [detail.id],
                    count: 1,
                    scheduled: detail.ebay?.status === "scheduled" ? (detail.ebay.startsAt ?? "") : null,
                  })
                }
                onRemove={() => act(() => api.ebayRemove(id, [detail.id]))}
              />
            )
          }
          onPick={
            detail.status === "done" || detail.status === "grading"
              ? (index) =>
                  api
                    .selectMatch(detail.id, index)
                    .then(setDetail)
                    .catch((e) => setError(errorText(e)))
              : undefined
          }
        />
      )}

      {publishing && (
        <EbayPublishDialog
          sessionId={id}
          ids={publishing.ids}
          count={publishing.count}
          scheduled={publishing.scheduled}
          onClose={() => setPublishing(null)}
        />
      )}

      {deleting && (
        <ConfirmDialog
          title={t("session.deleteCards.title", { count: deleting.length })}
          confirm={t("common.delete")}
          onClose={() => setDeleting(null)}
          onConfirm={() => api.deleteItems(id, deleting).then(() => deleted(deleting))}
        >
          {t("session.deleteCards.text", { count: deleting.length })}
          {session.remoteSessionId && ` ${t("session.deleteCards.remote")}`}
        </ConfirmDialog>
      )}

      {collecting && (
        <CollectionDialog
          itemIds={collecting}
          collections={inventory?.collections ?? []}
          onClose={() => setCollecting(null)}
          onDone={() => setChecked(new Set())}
        />
      )}
      {selling && <SoldDialog cards={selling} onClose={() => setSelling(null)} onDone={() => setChecked(new Set())} />}

      {locating && (
        <LabelDialog
          title={t("session.location.title", { count: locating.length })}
          hint={t("session.location.hint")}
          confirm={t("session.location.confirm")}
          suggestions={inventory?.locations ?? []}
          onClose={() => setLocating(null)}
          onSave={(location) =>
            groupByName("location", locating, location).then((n) => {
              setChecked(new Set());
              toast(t("session.toast.located", { count: n, location: location.trim() }));
            })
          }
        />
      )}

      {adding && <AddToCardsDialog session={session} itemIds={adding} onClose={() => setAdding(null)} />}
      {editing && (
        <BulkEditDialog itemIds={editing} onClose={() => setEditing(null)} onDone={() => setChecked(new Set())} />
      )}
      {actions.node}
    </div>
  );
}

function Chip({
  on,
  disabled,
  onClick,
  children,
}: {
  on: boolean;
  disabled?: boolean;
  onClick: () => void;
  children: ReactNode;
}) {
  return (
    <button
      className={clsx(
        "inline-flex items-center gap-1 rounded-full px-2.5 py-0.5 text-xs font-medium tabular-nums disabled:opacity-40",
        on
          ? "bg-accent text-white"
          : "bg-slate-100 text-slate-600 enabled:hover:bg-slate-200 dark:bg-slate-800 dark:text-slate-300 dark:enabled:hover:bg-slate-700",
      )}
      disabled={disabled && !on}
      onClick={onClick}
    >
      {children}
    </button>
  );
}

function Warning({ text, action, onAction }: { text: string; action: string; onAction: () => void }) {
  return (
    <div className="selectable mt-2 flex items-center gap-3 rounded-md border border-amber-200 bg-amber-50 px-3 py-2 text-sm text-amber-800 dark:border-amber-900 dark:bg-amber-950/40 dark:text-amber-300">
      <span className="flex-1">{text}</span>
      <button className="btn px-2 py-0.5 text-xs" onClick={onAction}>
        {action}
      </button>
    </div>
  );
}

/** Cards wait for the user's AI agent: what to ask it, with a button that copies the prompt. */
function AgentBanner({ prompt, children }: { prompt: string; children: ReactNode }) {
  const t = useT();
  const copy = () =>
    navigator.clipboard
      .writeText(prompt)
      .then(() => toast(t("common.copied")))
      .catch(toastError);
  return (
    <div className="mt-2 flex items-start gap-2 rounded-md bg-accent/5 px-3 py-2 text-sm text-slate-700 dark:bg-accent/10 dark:text-slate-200">
      <Bot className="mt-0.5 h-4 w-4 shrink-0 text-accent dark:text-blue-400" />
      <span className="flex-1">{children}</span>
      <button
        className="btn btn-ghost -my-1 shrink-0 px-1.5"
        onClick={copy}
        title={t("session.agentPrompt.copy")}
        aria-label={t("session.agentPrompt.copy")}
      >
        <Copy className="h-4 w-4" />
      </button>
    </div>
  );
}

/** The session's cards on eBay, or the job running for them. */
function EbayStatus({ session, job }: { session: Session; job: EbayProgress | null }) {
  const t = useT();
  const { ebayDrafts, ebayScheduled, ebayListed, ebaySold } = session.counts;
  if (!job && !session.ebayError && ebayDrafts + ebayScheduled + ebayListed + ebaySold === 0) return null;
  const parts = [
    ebayDrafts > 0 && t("session.ebay.drafts", { count: ebayDrafts }),
    ebayScheduled > 0 && t("session.ebay.scheduled", { count: ebayScheduled }),
    ebayListed > 0 && t("session.ebay.listed", { count: ebayListed }),
    ebaySold > 0 && t("session.ebay.sold", { count: ebaySold }),
  ].filter(Boolean);
  return (
    <span
      className={clsx("flex items-center gap-1", session.ebayError && !job && "text-amber-700 dark:text-amber-400")}
      title={session.ebayError ?? undefined}
    >
      <Store className="h-3.5 w-3.5" />
      {job ? (
        <>
          {job.total > 0
            ? t("session.ebay.runningProgress", { job: ebayJobLabels()[job.action], done: job.done, total: job.total })
            : t("session.ebay.running", { job: ebayJobLabels()[job.action] })}
          {job.action !== "refresh" && (
            <button
              className="ml-1 text-icon hover:text-slate-700"
              onClick={() => api.ebayCancel(session.id)}
              title={t("session.ebay.stop")}
              aria-label={t("session.ebay.stopLabel")}
            >
              <X className="h-3.5 w-3.5" />
            </button>
          )}
        </>
      ) : (
        <>
          {t("session.ebay.status", {
            status: session.ebayError ?? (parts.join(" · ") || t("session.ebay.nothingListed")),
          })}
          <button
            className="ml-1 text-icon hover:text-slate-700"
            onClick={() => api.ebayRefresh(session.id, true).catch(() => {})}
            title={t("session.ebay.check")}
            aria-label={t("session.ebay.checkLabel")}
          >
            <RefreshCw className="h-3 w-3" />
          </button>
        </>
      )}
    </span>
  );
}

/** The session name; click to rename in place (Enter saves, Escape cancels). */
function EditableTitle({ name, onRename }: { name: string; onRename: (name: string) => void }) {
  const t = useT();
  const [draft, setDraft] = useState<string | null>(null);
  // Enter closes the input, which then blurs: save once.
  const editing = useRef(false);
  if (draft == null)
    return (
      <button
        className="group flex min-w-0 items-center gap-1.5 text-left"
        onClick={() => {
          editing.current = true;
          setDraft(name);
        }}
        title={t("session.title.rename")}
      >
        <h1 className="truncate text-lg font-semibold">{name}</h1>
        <Pencil className="h-3.5 w-3.5 shrink-0 text-icon opacity-0 group-hover:opacity-100" />
      </button>
    );
  const finish = () => {
    if (!editing.current) return;
    editing.current = false;
    const next = draft.trim();
    setDraft(null);
    if (next && next !== name) onRename(next);
  };
  return (
    <input
      className="input max-w-md py-0.5 text-lg font-semibold"
      value={draft}
      autoFocus
      onFocus={(e) => e.target.select()}
      onChange={(e) => setDraft(e.target.value)}
      onBlur={finish}
      onKeyDown={(e) => {
        if (e.key === "Enter") finish();
        if (e.key === "Escape") {
          editing.current = false;
          setDraft(null);
        }
      }}
      aria-label={t("session.title.name")}
    />
  );
}
