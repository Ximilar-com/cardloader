import { open, save } from "@tauri-apps/plugin-dialog";
import { AlertTriangle, CheckCircle2, FolderOpen, Loader2, RotateCcw, Save, Trash2 } from "lucide-react";
import { useEffect, useState, type ReactNode } from "react";
import { useT } from "../i18n";
import { api, errorText, onBackupProgress, type BackupInfo, type BackupProgress, type CardQuery } from "../lib/api";
import { bytes, dateTime } from "../lib/format";
import { reveal } from "../lib/open";
import Modal, { ErrorNote } from "./Modal";
import { Check } from "./NewSessionDialog";

const ZIP = [{ name: "Cardloader backup", extensions: ["zip"] }];

/** `cardloader-backup-2026-12-10.zip`, by the computer's own date. */
function fileName(): string {
  const d = new Date();
  const two = (n: number) => String(n).padStart(2, "0");
  return `cardloader-backup-${d.getFullYear()}-${two(d.getMonth() + 1)}-${two(d.getDate())}.zip`;
}

/** How far the backup being written or read is, while one is. */
function useProgress(active: boolean): BackupProgress | null {
  const [progress, setProgress] = useState<BackupProgress | null>(null);
  useEffect(() => {
    if (!active) return;
    const off = onBackupProgress(setProgress);
    return () => {
      void off.then((f) => f());
      setProgress(null);
    };
  }, [active]);
  return active ? progress : null;
}

/** A card of the Settings page, as its own sections are drawn. */
function Section({ title, text, children }: { title: string; text: string; children: ReactNode }) {
  return (
    <section className="card space-y-4 p-5">
      <div>
        <h2 className="text-base font-semibold">{title}</h2>
        <p className="mt-0.5 text-sm text-faint">{text}</p>
      </div>
      {children}
    </section>
  );
}

/** Settings › Backup: everything Cardloader keeps as one file, and bringing such a file back. */
export default function Backup() {
  const t = useT();
  const [originals, setOriginals] = useState(false);
  const [saving, setSaving] = useState(false);
  const [saved, setSaved] = useState<BackupInfo | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [found, setFound] = useState<BackupInfo | null>(null);
  const [clearing, setClearing] = useState(false);
  const [cleared, setCleared] = useState(false);
  const progress = useProgress(saving);

  const write = async () => {
    setError(null);
    try {
      const path = await save({ defaultPath: fileName(), filters: ZIP });
      if (!path) return;
      setSaving(true);
      setSaved(null);
      setSaved(await api.exportBackup(path, originals));
    } catch (e) {
      setError(errorText(e));
    } finally {
      setSaving(false);
    }
  };

  const choose = async () => {
    setError(null);
    try {
      const path = await open({ multiple: false, directory: false, filters: ZIP });
      if (typeof path === "string") setFound(await api.inspectBackup(path));
    } catch (e) {
      setError(errorText(e));
    }
  };

  return (
    <>
      {error && <ErrorNote>{error}</ErrorNote>}
      <Section title={t("settings.backup.title")} text={t("settings.backup.text")}>
        <label className="flex cursor-pointer items-start gap-2 text-sm">
          <input
            type="checkbox"
            className="mt-0.5"
            checked={originals}
            disabled={saving}
            onChange={(e) => setOriginals(e.target.checked)}
          />
          <span>
            {t("settings.backup.originals")}
            <span className="block text-xs text-faint">{t("settings.backup.originalsHint")}</span>
          </span>
        </label>
        <div className="flex flex-wrap items-center gap-3">
          <button className="btn btn-primary" onClick={() => void write()} disabled={saving}>
            {saving ? <Loader2 className="h-4 w-4 animate-spin" /> : <Save className="h-4 w-4" />}{" "}
            {t("settings.backup.save")}
          </button>
          {saving && (
            <span className="text-sm text-faint">
              {progress ? t("settings.backup.files", { ...progress }) : t("settings.backup.starting")}
            </span>
          )}
        </div>
        {saved && (
          <div className="flex min-w-0 items-center gap-2 text-sm">
            <CheckCircle2 className="h-4 w-4 shrink-0 text-emerald-600" />
            <span className="min-w-0">
              {t("settings.backup.saved", { size: bytes(saved.bytes) })}
              <span className="selectable block truncate font-mono text-xs text-faint" title={saved.path}>
                {saved.path}
              </span>
            </span>
            <button className="btn shrink-0 px-2 py-0.5 text-xs" onClick={() => reveal(saved.path)}>
              <FolderOpen className="h-3.5 w-3.5" /> {t("settings.backup.show")}
            </button>
          </div>
        )}
        <p className="text-xs text-faint">{t("settings.backup.notIncluded")}</p>
      </Section>
      <Section title={t("settings.backup.restore.title")} text={t("settings.backup.restore.text")}>
        <button className="btn" onClick={() => void choose()} disabled={saving}>
          <RotateCcw className="h-4 w-4" /> {t("settings.backup.restore.choose")}
        </button>
      </Section>
      <Section title={t("settings.backup.clear.title")} text={t("settings.backup.clear.text")}>
        <div className="flex flex-wrap items-center gap-3">
          <button
            className="btn text-red-600 dark:text-red-400"
            onClick={() => {
              setCleared(false);
              setClearing(true);
            }}
            disabled={saving}
          >
            <Trash2 className="h-4 w-4" /> {t("settings.backup.clear.choose")}
          </button>
          {cleared && (
            <span className="flex items-center gap-2 text-sm">
              <CheckCircle2 className="h-4 w-4 shrink-0 text-emerald-600" /> {t("settings.backup.clear.done")}
            </span>
          )}
        </div>
      </Section>
      {found && <Restore backup={found} onClose={() => setFound(null)} />}
      {clearing && (
        <DeleteAll
          onClose={() => setClearing(false)}
          onDone={() => {
            setClearing(false);
            setCleared(true);
          }}
        />
      )}
    </>
  );
}

/** What the chosen backup holds, and the last question before it replaces everything. */
function Restore({ backup, onClose }: { backup: BackupInfo; onClose: () => void }) {
  const t = useT();
  const [state, setState] = useState<"ask" | "reading" | "restarting">("ask");
  const [error, setError] = useState<string | null>(null);
  const progress = useProgress(state === "reading");
  const busy = state !== "ask";

  const run = async () => {
    setError(null);
    setState("reading");
    try {
      await api.importBackup(backup.path);
      setState("restarting");
      await api.restartApp();
    } catch (e) {
      setError(errorText(e));
      setState("ask");
    }
  };

  const rows: [string, string][] = [
    [t("settings.backup.restore.made"), dateTime(backup.createdAt)],
    [t("settings.backup.restore.version"), backup.appVersion],
    [t("settings.backup.restore.sessions"), String(backup.sessions)],
    [t("settings.backup.restore.cards"), String(backup.cards)],
    [
      t("settings.backup.restore.pictures"),
      backup.originals
        ? t("settings.backup.restore.withOriginals", { files: backup.files, originals: backup.originals })
        : String(backup.files),
    ],
    [t("settings.backup.restore.size"), bytes(backup.bytes)],
  ];

  return (
    <Modal
      title={t("settings.backup.restore.confirmTitle")}
      // Once the backup is being read, the dialog stays until the app restarts or says why it can't.
      onClose={() => !busy && onClose()}
      width="max-w-lg"
      footer={
        <>
          <button className="btn" onClick={onClose} disabled={busy}>
            {t("common.cancel")}
          </button>
          <button className="btn btn-danger" onClick={() => void run()} disabled={busy}>
            {busy && <Loader2 className="h-4 w-4 animate-spin" />} {t("settings.backup.restore.confirm")}
          </button>
        </>
      }
    >
      <div className="space-y-4">
        <p className="selectable truncate font-mono text-xs text-faint" title={backup.path}>
          {backup.path}
        </p>
        <dl className="grid grid-cols-[150px_1fr] gap-x-4 gap-y-1.5 text-sm">
          {rows.map(([label, value]) => (
            <div key={label} className="contents">
              <dt className="text-faint">{label}</dt>
              <dd>{value}</dd>
            </div>
          ))}
        </dl>
        <div className="flex items-start gap-2 rounded-md border border-amber-200 bg-amber-50 px-3 py-2 text-sm text-amber-800 dark:border-amber-900 dark:bg-amber-950/40 dark:text-amber-200">
          <AlertTriangle className="mt-0.5 h-4 w-4 shrink-0" />
          <span>{t("settings.backup.restore.warning")}</span>
        </div>
        {state === "reading" && (
          <p className="text-sm text-faint">
            {progress ? t("settings.backup.files", { ...progress }) : t("settings.backup.starting")}
          </p>
        )}
        {state === "restarting" && <p className="text-sm text-faint">{t("settings.backup.restore.restarting")}</p>}
        {error && <ErrorNote>{error}</ErrorNote>}
      </div>
    </Modal>
  );
}

/** Every card that has a listing on eBay, sold or not. */
const ON_EBAY: CardQuery = {
  text: "",
  filter: "all",
  stock: "all",
  collectionId: null,
  locationId: null,
  ebay: "on_ebay",
};

/** What Cardloader holds, read when the question is asked. */
interface Held {
  sessions: number;
  cards: number;
  running: boolean;
  onEbay: number;
  groups: number;
  /** Conversations of the Chat page. */
  chats: number;
}

async function held(): Promise<Held> {
  const [sessions, listed, inventory, chats] = await Promise.all([
    api.listSessions(),
    api.searchCards(ON_EBAY, 1),
    api.getInventory(),
    api.listChats(),
  ]);
  return {
    sessions: sessions.length,
    cards: sessions.reduce((sum, s) => sum + s.counts.total, 0),
    running: sessions.some((s) => s.status === "running"),
    onEbay: listed.total,
    groups: inventory.collections.length + inventory.locations.length,
    chats: chats.length,
  };
}

/** What deleting everything takes away, and the last question before it does. */
function DeleteAll({ onClose, onDone }: { onClose: () => void; onDone: () => void }) {
  const t = useT();
  const [data, setData] = useState<Held | null>(null);
  const [groups, setGroups] = useState(true);
  const [leave, setLeave] = useState(false);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    let live = true;
    held()
      .then((h) => live && setData(h))
      .catch((e) => live && setError(errorText(e)));
    return () => {
      live = false;
    };
  }, []);

  const run = async () => {
    setError(null);
    setBusy(true);
    try {
      await api.deleteAllData(groups, leave);
      onDone();
    } catch (e) {
      setError(errorText(e));
      setBusy(false);
    }
  };

  const nothing = !!data && !data.sessions && !data.groups && !data.chats;
  const rows: [string, number][] = data
    ? [
        [t("settings.backup.restore.sessions"), data.sessions],
        [t("settings.backup.restore.cards"), data.cards],
        ...(data.onEbay ? ([[t("settings.backup.clear.onEbay"), data.onEbay]] as [string, number][]) : []),
        [t("settings.backup.clear.groups"), data.groups],
        [t("settings.backup.clear.chats"), data.chats],
      ]
    : [];

  return (
    <Modal
      title={t("settings.backup.clear.confirmTitle")}
      // Once it deletes, the dialog stays until it is done or says why it couldn't.
      onClose={() => !busy && onClose()}
      width="max-w-lg"
      footer={
        <>
          <button className="btn" onClick={onClose} disabled={busy}>
            {t("common.cancel")}
          </button>
          <button
            className="btn btn-danger"
            onClick={() => void run()}
            disabled={busy || !data || nothing || (data.onEbay > 0 && !leave)}
          >
            {busy && <Loader2 className="h-4 w-4 animate-spin" />}{" "}
            {busy ? t("settings.backup.clear.deleting") : t("settings.backup.clear.confirm")}
          </button>
        </>
      }
    >
      <div className="space-y-4">
        {!data && !error && <Loader2 className="h-4 w-4 animate-spin text-icon" />}
        {data && (
          <dl className="grid grid-cols-[200px_1fr] gap-x-4 gap-y-1.5 text-sm">
            {rows.map(([label, value]) => (
              <div key={label} className="contents">
                <dt className="text-faint">{label}</dt>
                <dd>{value}</dd>
              </div>
            ))}
          </dl>
        )}
        {nothing && <p className="text-sm text-faint">{t("settings.backup.clear.nothing")}</p>}
        {data && !nothing && (
          <>
            {data.groups > 0 && (
              <div>
                <Check
                  label={t("settings.backup.clear.alsoGroups")}
                  checked={groups}
                  onChange={setGroups}
                  disabled={busy}
                />
                {!groups && <p className="mt-1 pl-6 text-xs text-faint">{t("settings.backup.clear.groupsKept")}</p>}
              </div>
            )}
            <div className="flex items-start gap-2 rounded-md border border-amber-200 bg-amber-50 px-3 py-2 text-sm text-amber-800 dark:border-amber-900 dark:bg-amber-950/40 dark:text-amber-200">
              <AlertTriangle className="mt-0.5 h-4 w-4 shrink-0" />
              <span>
                {t("settings.backup.clear.warning")}
                {data.running && <> {t("settings.backup.clear.running")}</>}
              </span>
            </div>
            {data.onEbay > 0 && (
              <div className="space-y-2 rounded-md border border-red-200 bg-red-50 px-3 py-2 text-sm text-red-800 dark:border-red-900 dark:bg-red-950/40 dark:text-red-200">
                <p>{t("settings.backup.clear.ebay", { count: data.onEbay })}</p>
                <Check
                  label={t("settings.backup.clear.leaveListings")}
                  checked={leave}
                  onChange={setLeave}
                  disabled={busy}
                />
              </div>
            )}
          </>
        )}
        {error && <ErrorNote>{error}</ErrorNote>}
      </div>
    </Modal>
  );
}
