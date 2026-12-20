// Chat: an assistant that answers from what Cardloader keeps and changes it when asked. `/chat` starts a
// conversation (the input in the middle, the conversations under it); `/chat/:id` is one of them. The assistant
// itself runs in Rust (`chat/mod.rs`): this page shows what was said, and gives the user's yes or no to the
// changes it asks about.

import clsx from "clsx";
import {
  AlertTriangle,
  ArrowLeft,
  ArrowUp,
  Ban,
  Check,
  ChevronRight,
  Clock,
  Image as ImageIcon,
  Loader2,
  Plus,
  Square,
  Trash2,
  X,
} from "lucide-react";
import { useEffect, useId, useLayoutEffect, useRef, useState, type ReactNode } from "react";
import { useNavigate, useParams } from "react-router-dom";
import { LlmModelInput, useLlmServiceOptions } from "../components/LlmFields";
import Markdown from "../components/Markdown";
import Menu from "../components/Menu";
import Modal from "../components/Modal";
import Select from "../components/Select";
import { Tokens } from "../components/StatusChip";
import Tip from "../components/Tip";
import { toast, toastError } from "../components/Toast";
import { locale, rich, useT } from "../i18n";
import {
  api,
  onChatUpdated,
  type Chat,
  type ChatCall,
  type ChatMessage,
  type ChatResult,
  type ChatView,
  type LlmService,
  type SettingsView,
} from "../lib/api";
import { dateTime, LLM_NAMES, LLM_SERVICES, llmModelOf } from "../lib/format";

type Mode = "ask" | "run";

export default function ChatPage() {
  const { id } = useParams();
  return id ? <Conversation key={id} id={id} /> : <Start />;
}

/** The settings as stored, and the way the assistant treats changes, which is kept the moment it is chosen. */
function useChatSettings(): { settings: SettingsView | null; mode: Mode; setMode: (mode: Mode) => void } {
  const [settings, setSettings] = useState<SettingsView | null>(null);
  const [chosen, setChosen] = useState<Mode | null>(null);
  useEffect(() => {
    let live = true;
    api
      .getSettings()
      .then((s) => live && setSettings(s))
      .catch(toastError);
    return () => {
      live = false;
    };
  }, []);
  const setMode = (mode: Mode) => {
    setChosen(mode);
    api.setChatMode(mode).catch(toastError);
  };
  return { settings, mode: chosen ?? (settings?.chat.mode === "run" ? "run" : "ask"), setMode };
}

/** The conversations, the one last written in first, following what the assistant does in them. */
function useChats(): [Chat[] | null, (id: string) => void] {
  const [chats, setChats] = useState<Chat[] | null>(null);
  useEffect(() => {
    let live = true;
    api
      .listChats()
      .then((list) => live && setChats(list))
      .catch(toastError);
    const unlisten = onChatUpdated((chat) =>
      setChats((list) => list && [chat, ...list.filter((c) => c.id !== chat.id)]),
    );
    return () => {
      live = false;
      void unlisten.then((stop) => stop());
    };
  }, []);
  return [chats, (id) => setChats((list) => list && list.filter((c) => c.id !== id))];
}

/** How the assistant treats changes. What the chosen way means is its tip: the field is too narrow to say it. */
function ModeSelect({ mode, onChange }: { mode: Mode; onChange: (mode: Mode) => void }) {
  const t = useT();
  return (
    <Tip as="div" text={mode === "run" ? t("chat.mode.runHint") : t("chat.mode.askHint")}>
      <Select
        value={mode}
        onChange={onChange}
        aria-label={t("chat.mode.label")}
        options={[
          { value: "ask", label: t("chat.mode.ask") },
          { value: "run", label: t("chat.mode.run") },
        ]}
      />
    </Tip>
  );
}

/** Where a message is written: Enter sends it, Shift + Enter starts a new line. */
function Composer({
  value,
  onChange,
  onSend,
  onStop,
  running,
  busy,
  placeholder,
}: {
  value: string;
  onChange: (text: string) => void;
  onSend: () => void;
  onStop?: () => void;
  /** The assistant is answering: nothing can be sent, but it can be stopped. */
  running?: boolean;
  busy?: boolean;
  placeholder: string;
}) {
  const t = useT();
  const area = useRef<HTMLTextAreaElement>(null);
  // As tall as what is written, up to about eight lines.
  useLayoutEffect(() => {
    const el = area.current;
    if (!el) return;
    el.style.height = "auto";
    el.style.height = `${Math.min(el.scrollHeight, 200)}px`;
  }, [value]);
  const can = !running && !busy && value.trim().length > 0;
  return (
    <div className="card flex items-end gap-2 p-2 shadow-xs focus-within:border-accent focus-within:ring-2 focus-within:ring-accent/20">
      <textarea
        ref={area}
        rows={1}
        autoFocus
        value={value}
        placeholder={placeholder}
        aria-label={placeholder}
        onChange={(e) => onChange(e.target.value)}
        onKeyDown={(e) => {
          // Not the Enter that chooses a word while one is being composed (Japanese, Korean).
          if (e.key !== "Enter" || e.shiftKey || e.nativeEvent.isComposing) return;
          e.preventDefault();
          if (can) onSend();
        }}
        className="max-h-[200px] min-h-8 flex-1 resize-none bg-transparent px-2 py-1.5 text-sm outline-none placeholder:text-faint"
      />
      {running ? (
        <button className="btn" onClick={onStop}>
          <Square className="h-3.5 w-3.5" /> {t("chat.input.stop")}
        </button>
      ) : (
        <button
          className="btn btn-primary px-2"
          onClick={onSend}
          disabled={!can}
          title={t("chat.input.send")}
          aria-label={t("chat.input.send")}
        >
          {busy ? <Loader2 className="h-4 w-4 animate-spin" /> : <ArrowUp className="h-4 w-4" />}
        </button>
      )}
    </div>
  );
}

const EXAMPLES = ["analyse", "valuable", "listings", "boxes"] as const;

function Start() {
  const t = useT();
  const navigate = useNavigate();
  const { settings, mode, setMode } = useChatSettings();
  const [chats, forget] = useChats();
  const [text, setText] = useState("");
  const [choice, setChoice] = useState<{ service: LlmService; model: string } | null>(null);
  const [sending, setSending] = useState(false);
  const [deleting, setDeleting] = useState<Chat | null>(null);
  const modelId = useId();

  const keys = settings?.llmKeys ?? [];
  // As the last conversation began, else as LLM services says, but a service that has a key before one without.
  const usual = LLM_SERVICES.find((s) => s === settings?.chat.service) ?? settings?.llm.service ?? "claude";
  const service = choice?.service ?? (keys.includes(usual) || !keys.length ? usual : keys[0]);
  const model = choice?.model ?? (settings?.chat.service === service ? settings.chat.model : "");
  const keyed = keys.includes(service);
  const services = useLlmServiceOptions(settings ? keys : LLM_SERVICES);

  const send = async () => {
    setSending(true);
    try {
      const view = await api.sendChat(null, text, service, model.trim() || undefined);
      navigate(`/chat/${view.id}`);
    } catch (e) {
      toastError(e);
      setSending(false);
    }
  };

  return (
    <div className="flex h-full flex-col">
      <section className="flex min-h-0 flex-1 flex-col items-center overflow-y-auto px-6">
        <div className="my-auto w-full max-w-3xl py-8">
          <h1 className="text-center text-xl font-semibold">{t("chat.start.heading")}</h1>
          <p className="mx-auto mt-2 max-w-xl text-center text-sm text-faint">{t("chat.start.text")}</p>
          <div className="mt-6">
            <Composer
              value={text}
              onChange={setText}
              onSend={() => void send()}
              busy={sending || !settings || !keyed}
              placeholder={t("chat.input.first")}
            />
          </div>
          <div className="mt-3 grid grid-cols-[minmax(0,9rem)_minmax(0,1fr)_minmax(0,18rem)] gap-2">
            <Select
              value={service}
              // A model is one service's: another service starts with its own.
              onChange={(s) => setChoice({ service: s, model: "" })}
              options={services}
              aria-label={t("chat.model.service")}
            />
            <label className="sr-only" htmlFor={modelId}>
              {t("chat.model.model")}
            </label>
            <LlmModelInput
              id={modelId}
              service={service}
              keyed={keyed}
              value={model}
              onChange={(m) => setChoice({ service, model: m })}
              placeholder={
                settings ? t("newSession.llm.fromSettings", { model: llmModelOf(settings.llm, service) }) : ""
              }
            />
            <ModeSelect mode={mode} onChange={setMode} />
          </div>
          {settings && !keyed ? (
            <p className="mt-3 flex items-start gap-1.5 text-sm text-amber-700 dark:text-amber-400">
              <AlertTriangle className="mt-0.5 h-4 w-4 shrink-0" />
              <span>
                {rich(t("chat.model.noKey", { service: LLM_NAMES[service] }), {
                  link: (inner) => (
                    <button
                      className="font-medium underline"
                      onClick={() => navigate("/settings", { state: { section: "llm" } })}
                    >
                      {inner}
                    </button>
                  ),
                })}
              </span>
            </p>
          ) : (
            <p className="mt-3 text-xs text-faint">{t("chat.model.sends", { service: LLM_NAMES[service] })}</p>
          )}
          <div className="mt-5 flex flex-wrap justify-center gap-2">
            {EXAMPLES.map((key) => (
              <button
                key={key}
                className="rounded-full border border-slate-200 px-3 py-1 text-xs text-slate-600 hover:bg-slate-50 dark:border-slate-800 dark:text-slate-300 dark:hover:bg-slate-900"
                onClick={() => setText(t(`chat.start.examples.${key}`))}
              >
                {t(`chat.start.examples.${key}`)}
              </button>
            ))}
          </div>
        </div>
      </section>

      <section className="max-h-[42%] shrink-0 overflow-y-auto border-t border-slate-200 dark:border-slate-800">
        {chats && chats.length === 0 && (
          <p className="px-6 py-6 text-center text-sm text-faint">{t("chat.list.empty")}</p>
        )}
        {chats && chats.length > 0 && (
          <table className="w-full text-sm">
            <thead className="sticky top-0 z-10 bg-white text-left text-xs whitespace-nowrap text-faint uppercase dark:bg-slate-950">
              <tr className="border-b border-slate-200 dark:border-slate-800">
                <th className="px-6 py-2 font-medium">{t("chat.list.name")}</th>
                <th className="px-3 py-2 font-medium">{t("chat.list.model")}</th>
                <th className="px-3 py-2 text-right font-medium">{t("chat.list.messages")}</th>
                <th className="px-3 py-2 text-right font-medium">{t("chat.list.tokens")}</th>
                <th className="px-3 py-2 font-medium">{t("chat.list.updated")}</th>
                <th className="w-12 pr-4" />
              </tr>
            </thead>
            <tbody>
              {chats.map((chat) => (
                <tr
                  key={chat.id}
                  onClick={() => navigate(`/chat/${chat.id}`)}
                  className="cursor-pointer border-b border-slate-100 hover:bg-slate-50 dark:border-slate-900 dark:hover:bg-slate-900"
                >
                  <td className="w-full max-w-0 px-6 py-2.5">
                    <span className="flex items-center gap-2">
                      <span className="truncate" title={chat.title}>
                        {chat.title}
                      </span>
                      <Doing chat={chat} />
                    </span>
                  </td>
                  <td className="px-3 py-2.5 whitespace-nowrap text-faint">
                    {LLM_NAMES[chat.service]} · <span className="font-mono text-xs">{chat.model}</span>
                  </td>
                  <td className="px-3 py-2.5 text-right tabular-nums">{chat.questions}</td>
                  <td className="px-3 py-2.5 text-right tabular-nums">
                    {(chat.inputTokens + chat.outputTokens).toLocaleString(locale())}
                  </td>
                  <td className="px-3 py-2.5 whitespace-nowrap text-faint">{dateTime(chat.updatedAt)}</td>
                  <td className="pr-4 text-right" onClick={(e) => e.stopPropagation()}>
                    <Menu
                      label={t("chat.list.actions", { name: chat.title })}
                      items={[
                        { label: t("common.delete"), icon: Trash2, danger: true, onClick: () => setDeleting(chat) },
                      ]}
                    />
                  </td>
                </tr>
              ))}
            </tbody>
          </table>
        )}
      </section>

      {deleting && (
        <DeleteChat chat={deleting} onClose={() => setDeleting(null)} onDeleted={() => forget(deleting.id)} />
      )}
    </div>
  );
}

/** What the assistant is doing in a conversation right now, if anything. */
function Doing({ chat }: { chat: Chat }) {
  const t = useT();
  if (chat.asks)
    return (
      <span className="shrink-0 rounded bg-amber-100 px-1.5 py-0.5 text-2xs font-medium text-amber-800 dark:bg-amber-950 dark:text-amber-300">
        {t("chat.list.asks")}
      </span>
    );
  if (chat.running)
    return (
      <span className="flex shrink-0 items-center gap-1 text-xs text-faint">
        <Loader2 className="h-3.5 w-3.5 animate-spin text-icon" /> {t("chat.list.answering")}
      </span>
    );
  return null;
}

function DeleteChat({ chat, onClose, onDeleted }: { chat: Chat; onClose: () => void; onDeleted: () => void }) {
  const t = useT();
  const run = () =>
    api
      .deleteChat(chat.id)
      .then(() => {
        toast(t("chat.list.deleted"));
        onClose();
        onDeleted();
      })
      .catch(toastError);
  return (
    <Modal
      title={t("chat.list.deleteTitle", { name: chat.title })}
      width="max-w-md"
      onClose={onClose}
      footer={
        <>
          <button className="btn" onClick={onClose}>
            {t("common.cancel")}
          </button>
          <button className="btn btn-danger" onClick={() => void run()}>
            {t("common.delete")}
          </button>
        </>
      }
    >
      <p className="text-sm">{t("chat.list.deleteText")}</p>
    </Modal>
  );
}

function Conversation({ id }: { id: string }) {
  const t = useT();
  const navigate = useNavigate();
  const { mode, setMode } = useChatSettings();
  const [view, setView] = useState<ChatView | null>(null);
  const [gone, setGone] = useState(false);
  const [text, setText] = useState("");
  const [deleting, setDeleting] = useState(false);
  const scroller = useRef<HTMLDivElement>(null);
  // Whether the newest message is in sight: only then does the page follow what is added.
  const follows = useRef(true);
  // Answers to `getChat` can pass each other; only the last one asked for is shown.
  const asked = useRef(0);

  useEffect(() => {
    let live = true;
    const load = () => {
      const mine = ++asked.current;
      api
        .getChat(id)
        .then((v) => live && mine === asked.current && setView(v))
        .catch(() => live && mine === asked.current && setGone(true));
    };
    load();
    const unlisten = onChatUpdated((chat) => chat.id === id && load());
    return () => {
      live = false;
      void unlisten.then((stop) => stop());
    };
  }, [id]);

  useEffect(() => {
    const el = scroller.current;
    if (el && follows.current) el.scrollTop = el.scrollHeight;
  }, [view]);

  const send = async () => {
    const message = text;
    setText("");
    follows.current = true;
    try {
      asked.current++;
      setView(await api.sendChat(id, message));
    } catch (e) {
      setText(message);
      toastError(e);
    }
  };
  const decide = (call: string, allow: boolean) => api.answerChat(id, call, allow).catch(toastError);

  if (gone)
    return (
      <div className="flex h-full flex-col items-center justify-center gap-3">
        <p className="text-sm text-faint">{t("chat.gone")}</p>
        <button className="btn" onClick={() => navigate("/chat")}>
          <ArrowLeft className="h-4 w-4" /> {t("chat.back")}
        </button>
      </div>
    );

  return (
    <div className="flex h-full flex-col">
      <header className="flex items-center gap-3 border-b border-slate-200 px-4 py-3 dark:border-slate-800">
        <button
          className="btn btn-ghost px-2"
          onClick={() => navigate("/chat")}
          title={t("chat.back")}
          aria-label={t("chat.back")}
        >
          <ArrowLeft className="h-4 w-4" />
        </button>
        <div className="min-w-0 flex-1">
          <h1 className="truncate text-base font-semibold" title={view?.title}>
            {view?.title ?? " "}
          </h1>
          {view && (
            <p className="flex items-center gap-2 truncate text-xs text-faint">
              <span>
                {LLM_NAMES[view.service]} · <span className="font-mono">{view.model}</span>
              </span>
              {view.inputTokens + view.outputTokens > 0 && (
                <>
                  <span aria-hidden>·</span>
                  <Tokens input={view.inputTokens} output={view.outputTokens} />
                </>
              )}
            </p>
          )}
        </div>
        <div className="w-72 shrink-0">
          <ModeSelect mode={mode} onChange={setMode} />
        </div>
        <button className="btn" onClick={() => navigate("/chat")}>
          <Plus className="h-4 w-4" /> {t("chat.newChat")}
        </button>
        <Menu items={[{ label: t("common.delete"), icon: Trash2, danger: true, onClick: () => setDeleting(true) }]} />
      </header>

      <div
        ref={scroller}
        className="min-h-0 flex-1 overflow-y-auto"
        onScroll={(e) => {
          const el = e.currentTarget;
          follows.current = el.scrollHeight - el.scrollTop - el.clientHeight < 80;
        }}
      >
        <div className="mx-auto flex w-full max-w-3xl flex-col gap-4 px-6 py-6">
          {view && <Messages view={view} onDecide={decide} />}
        </div>
      </div>

      <footer className="px-6 pb-4">
        <div className="mx-auto w-full max-w-3xl">
          <Composer
            value={text}
            onChange={setText}
            onSend={() => void send()}
            onStop={() => void api.stopChat(id).catch(toastError)}
            running={!!view?.running}
            busy={!view}
            placeholder={t("chat.input.next")}
          />
          <p className="mt-1.5 text-center text-2xs text-faint">{t("chat.input.keys")}</p>
        </div>
      </footer>

      {deleting && view && (
        <DeleteChat chat={view} onClose={() => setDeleting(false)} onDeleted={() => navigate("/chat")} />
      )}
    </div>
  );
}

type StepState = "asking" | "running" | "waiting" | "done" | "failed" | "declined" | "notRun";

function Messages({ view, onDecide }: { view: ChatView; onDecide: (call: string, allow: boolean) => void }) {
  const t = useT();
  const { messages } = view;
  const out: ReactNode[] = [];
  // Whether a tool of the newest reply is still to run, which is then what the assistant is doing.
  let open = false;
  messages.forEach((message, i) => {
    switch (message.kind) {
      case "user":
        out.push(
          <div
            key={message.id}
            title={dateTime(message.at)}
            className="tinted ml-auto max-w-[85%] rounded-2xl bg-accent/10 px-3.5 py-2 text-sm break-words whitespace-pre-wrap dark:bg-accent/25"
          >
            {message.text}
          </div>,
        );
        break;
      case "model": {
        // Its tools' answers are the message after it, as far as they have answered.
        const next: ChatMessage | undefined = messages[i + 1];
        const results = next?.kind === "results" ? next.results : [];
        const last = i >= messages.length - 2;
        let first = true;
        const steps = message.calls.map((call) => {
          const result = results.find((r) => r.id === call.id);
          let state: StepState;
          if (result) state = result.state === "stopped" ? "notRun" : result.state;
          else if (!view.running || !last) state = "notRun";
          else if (view.asks === call.id) state = "asking";
          else state = first ? "running" : "waiting";
          if (!result) {
            first = false;
            open ||= last && view.running;
          }
          return <Step key={call.id} call={call} result={result} state={state} onDecide={onDecide} />;
        });
        out.push(
          <div key={message.id} className="space-y-2">
            {message.text && <Markdown text={message.text} />}
            {steps.length > 0 && <div className="space-y-1.5">{steps}</div>}
          </div>,
        );
        break;
      }
      case "note":
        out.push(<Note key={message.id} code={message.code} text={message.text} />);
        break;
      case "results":
        break;
    }
  });
  if (view.running && !open)
    out.push(
      <p key="thinking" className="flex items-center gap-2 text-sm text-faint">
        <Loader2 className="h-4 w-4 animate-spin text-icon" /> {t("chat.thinking")}
      </p>,
    );
  return out;
}

function Note({ code, text }: { code: string; text: string }) {
  const t = useT();
  if (code === "error")
    return (
      <p className="flex items-start gap-1.5 text-sm text-red-600 dark:text-red-400">
        <AlertTriangle className="mt-0.5 h-4 w-4 shrink-0" />
        <span className="min-w-0 break-words">{t("chat.note.error", { error: text })}</span>
      </p>
    );
  const said =
    code === "stopped" ? t("chat.note.stopped") : code === "steps" ? t("chat.note.steps") : t("chat.note.empty");
  return <p className="text-sm text-faint">{said}</p>;
}

/** A tool's arguments as the model gave them: lists on a line, anything deeper as JSON. */
function shown(value: unknown): string {
  if (typeof value === "string") return value;
  if (Array.isArray(value) && value.every((v) => v === null || typeof v !== "object")) return value.join(", ");
  return JSON.stringify(value);
}

function entries(value: unknown): [string, unknown][] {
  return value && typeof value === "object" && !Array.isArray(value) ? Object.entries(value) : [];
}

const clip = (text: string, max: number) => (text.length > max ? `${text.slice(0, max - 1)}…` : text);

function Arguments({ value }: { value: unknown }) {
  const list = entries(value);
  if (!list.length) return null;
  return (
    <dl className="grid grid-cols-[auto_minmax(0,1fr)] gap-x-3 gap-y-0.5 text-xs">
      {list.map(([key, v]) => (
        <div key={key} className="contents">
          <dt className="font-mono text-faint">{key}</dt>
          <dd className="break-words">{clip(shown(v), 600)}</dd>
        </div>
      ))}
    </dl>
  );
}

/** A tool the assistant asked for: what it is, with what, and on a click what it answered. */
function Step({
  call,
  result,
  state,
  onDecide,
}: {
  call: ChatCall;
  result: ChatResult | undefined;
  state: StepState;
  onDecide: (call: string, allow: boolean) => void;
}) {
  const t = useT();
  const [open, setOpen] = useState(false);
  if (state === "asking") return <Ask call={call} onDecide={onDecide} />;
  const name = call.title || call.name;
  const brief = entries(call.arguments)
    .map(([key, v]) => `${key}: ${clip(shown(v), 40)}`)
    .join(" · ");
  const [Icon, tone, label] = {
    running: [Loader2, "animate-spin text-icon", t("chat.step.running")],
    waiting: [Clock, "text-icon", t("chat.step.waiting")],
    done: [Check, "text-green-700 dark:text-green-400", ""],
    failed: [X, "text-red-600 dark:text-red-400", t("chat.step.failed")],
    declined: [Ban, "text-icon", t("chat.step.declined")],
    notRun: [Ban, "text-icon", t("chat.step.notRun")],
  }[state] as [typeof Check, string, string];
  return (
    <div className="rounded-md border border-slate-200 dark:border-slate-800">
      <button
        className="flex w-full items-center gap-2 px-2.5 py-1.5 text-left text-sm"
        onClick={() => setOpen(!open)}
        aria-expanded={open}
      >
        <Icon className={clsx("h-4 w-4 shrink-0", tone)} />
        <span className="shrink-0 font-medium">{name}</span>
        <span className="min-w-0 flex-1 truncate text-xs text-faint">{brief}</span>
        {label && (
          <span
            className={clsx("shrink-0 text-xs", state === "failed" ? "text-red-600 dark:text-red-400" : "text-faint")}
          >
            {label}
          </span>
        )}
        <ChevronRight className={clsx("h-4 w-4 shrink-0 text-icon transition-transform", open && "rotate-90")} />
      </button>
      {open && (
        <div className="space-y-2 border-t border-slate-200 px-2.5 py-2 dark:border-slate-800">
          <p className="font-mono text-xs text-faint">{call.name}</p>
          <Arguments value={call.arguments} />
          {result && (
            <>
              <p className="flex items-center gap-2 text-xs text-faint">
                {t("chat.step.answered")}
                {result.pictures > 0 && (
                  <span className="flex items-center gap-1">
                    <ImageIcon className="h-3.5 w-3.5 text-icon" />{" "}
                    {t("chat.step.pictures", { count: result.pictures })}
                  </span>
                )}
              </p>
              <pre className="max-h-64 overflow-auto rounded bg-slate-100 px-2.5 py-2 font-mono text-xs break-words whitespace-pre-wrap dark:bg-slate-900">
                {pretty(result.text)}
              </pre>
            </>
          )}
        </div>
      )}
    </div>
  );
}

/** A tool's answer is compact JSON: laid out when it is whole, as it came when it was cut. */
function pretty(text: string): string {
  try {
    return JSON.stringify(JSON.parse(text), null, 2);
  } catch {
    return text;
  }
}

/** A change the assistant wants to make, waiting for the user's yes or no. */
function Ask({ call, onDecide }: { call: ChatCall; onDecide: (call: string, allow: boolean) => void }) {
  const t = useT();
  const [answered, setAnswered] = useState(false);
  const what =
    call.group === "market"
      ? t("chat.ask.market")
      : call.group === "delete"
        ? t("chat.ask.delete")
        : call.group === "settings"
          ? t("chat.ask.settings")
          : t("chat.ask.run");
  const decide = (allow: boolean) => {
    setAnswered(true);
    onDecide(call.id, allow);
  };
  return (
    <div className="rounded-md border border-amber-300 bg-amber-50 p-3 dark:border-amber-900 dark:bg-amber-950/40">
      <p className="text-xs text-amber-800 dark:text-amber-200">{t("chat.ask.title")}</p>
      <p className="mt-0.5 text-sm font-semibold">{call.title || call.name}</p>
      <div className="mt-2 [--color-faint:var(--faint-on-tint)]">
        <Arguments value={call.arguments} />
      </div>
      <p className="mt-2 text-xs text-amber-800 dark:text-amber-200">{what}</p>
      <div className="mt-3 flex gap-2">
        <button className="btn btn-primary" disabled={answered} onClick={() => decide(true)}>
          <Check className="h-4 w-4" /> {t("chat.ask.allow")}
        </button>
        <button className="btn" disabled={answered} onClick={() => decide(false)}>
          <X className="h-4 w-4" /> {t("chat.ask.decline")}
        </button>
      </div>
    </div>
  );
}
