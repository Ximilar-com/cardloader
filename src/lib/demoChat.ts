// The browser preview's assistant (`demo.ts`): it answers from the demo's cards as the real one would from its
// tools, step by step and with the same questions before a change, so the Chat page can be looked at in a
// browser. It changes nothing: what it is allowed to do, it only says it did.

import { emit } from "@tauri-apps/api/event";
import type {
  Chat,
  ChatCall,
  ChatGroup,
  ChatMessage,
  ChatView,
  ItemSummary,
  LlmService,
  Session,
  SettingsView,
} from "./api";
import { LLM_NAMES, llmModelOf, price } from "./format";

/** What the demo holds, read when the assistant looks. */
export interface DemoData {
  settings: SettingsView;
  sessions: () => Session[];
  cards: () => ItemSummary[];
}

interface DemoChat extends ChatView {
  /** The user's yes or no to the call that waits, or null when the answer is stopped. */
  decide?: (allow: boolean | null) => void;
  stopped?: boolean;
}

/** What a message is answered with: a tool, what it returns, and what is said of that. */
interface Plan {
  say: string;
  tool: [name: string, title: string, group: ChatGroup];
  arguments: Record<string, unknown>;
  result: () => unknown;
  answer: () => string;
}

const STOPPED = "Not run: the user stopped the answer before this.";
const DECLINED =
  "Not run: the user declined it. Don't ask for it again; say what wasn't done and ask what they want instead.";
const DEMO = "This is the browser demo, so nothing was changed.";

const chats: DemoChat[] = [];
let nextId = 1;

const wait = (ms: number) => new Promise((resolve) => setTimeout(resolve, ms));

function summary(chat: DemoChat): Chat {
  const { id, title, service, model, createdAt, updatedAt, inputTokens, outputTokens, questions, running, asks } = chat;
  return { id, title, service, model, createdAt, updatedAt, inputTokens, outputTokens, questions, running, asks };
}

function view(chat: DemoChat): ChatView {
  return { ...summary(chat), messages: structuredClone(chat.messages) };
}

function told(chat: DemoChat) {
  chat.updatedAt = new Date().toISOString();
  if (chats.includes(chat)) void emit("chat-updated", summary(chat));
}

function plan(text: string, data: DemoData): Plan {
  // The demo's sessions repeat their cards: each one once.
  const seen = new Set<string>();
  const cards = data
    .cards()
    .filter((c) => c.name && !seen.has(c.name) && seen.add(c.name))
    .sort((a, b) => (b.price ?? 0) - (a.price ?? 0));
  const sessions = data.sessions();
  const row = (c: ItemSummary) => `| ${c.name} | ${c.setName || "—"} | ${price(c.price, c.priceCurrency)} |`;
  if (/delet|remov|lösch|supprim|borra|elimin|exclu|削除|삭제/i.test(text))
    return {
      say: "I'll delete the newest session.",
      tool: ["delete_session", "Delete a session", "delete"],
      arguments: { session: "latest" },
      result: () => ({ deleted: false, demo: true }),
      answer: () => `${DEMO} In the app, the session and its cards would be gone now.`,
    };
  if (/publi|veröffentlich|公開|게시/i.test(text))
    return {
      say: "I'll publish the prepared listings of your newest session.",
      tool: ["ebay_publish", "Publish eBay listings", "market"],
      arguments: { session: "latest" },
      result: () => ({ started: false, demo: true }),
      answer: () => `${DEMO} In the app, the listings would be going live on eBay now.`,
    };
  if (/analy|folder|scan|ordner|dossier|carpeta|cartella|pasta|フォルダ|폴더/i.test(text))
    return {
      say: "I'll start a session for that folder.",
      tool: ["create_session", "Create and run a session", "run"],
      arguments: { path: "/Users/demo/Cards/new", card_type: "tcg" },
      result: () => ({ id: "demo", status: "running", demo: true }),
      answer: () =>
        `${DEMO} In the app, a session would be running on that folder, and I would tell you what it found.`,
    };
  if (/ebay|listing|angebot|annonce|anuncio|inserzion|出品|리스팅/i.test(text)) {
    const on = (status: string) => cards.filter((c) => c.ebay?.status === status);
    const [live, drafts] = [on("listed"), on("draft")];
    return {
      say: "Let me look at your listings.",
      tool: ["search_cards", "Search cards", "read"],
      arguments: { ebay: "on_ebay", limit: 100 },
      result: () => ({ total: live.length + drafts.length, cards: [...live, ...drafts].map((c) => c.name) }),
      answer: () =>
        `**${live.length}` +
        ` ${live.length === 1 ? "listing is" : "listings are"} live** on eBay, and ${drafts.length} more ` +
        `${drafts.length === 1 ? "is" : "are"} prepared but unpublished.` +
        (live.length ? `\n\n| Card | Set | Price |\n|:--|:--|--:|\n${live.slice(0, 5).map(row).join("\n")}` : ""),
    };
  }
  if (/box|where|location|schachtel|boîte|caja|scatol|caixa|箱|상자/i.test(text)) {
    const boxes = new Map<string, number>();
    for (const c of cards) boxes.set(c.location || "No box", (boxes.get(c.location || "No box") ?? 0) + 1);
    return {
      say: "Let me count them.",
      tool: ["get_inventory", "Collections and boxes", "read"],
      arguments: {},
      result: () => ({ locations: [...boxes].map(([name, count]) => ({ name, cards: count })) }),
      answer: () =>
        `Your cards by box:\n\n| Box | Cards |\n|:--|--:|\n` +
        [...boxes].map(([name, count]) => `| ${name} | ${count} |`).join("\n"),
    };
  }
  if (/valu|worth|expens|price|wert|teuer|vaut|prix|vale|precio|prezzo|preço|価値|가치/i.test(text))
    return {
      say: "Let me look at your cards.",
      tool: ["search_cards", "Search cards", "read"],
      arguments: { limit: 100 },
      result: () => ({ total: cards.length, cards: cards.slice(0, 5).map((c) => ({ name: c.name, price: c.price })) }),
      answer: () =>
        cards.length
          ? `Your most valuable card is **${cards[0].name}**` +
            ` (${cards[0].setName || "set unknown"}) at **${price(cards[0].price, cards[0].priceCurrency)}**.` +
            `\n\nThe top five:\n\n| Card | Set | Price |\n|:--|:--|--:|\n${cards.slice(0, 5).map(row).join("\n")}`
          : "There are no identified cards yet.",
    };
  return {
    say: "Let me look at your sessions.",
    tool: ["list_sessions", "List sessions", "read"],
    arguments: { limit: 5 },
    result: () => ({ sessions: sessions.slice(0, 5).map((s) => ({ name: s.name, cards: s.counts.total })) }),
    answer: () =>
      sessions.length
        ? `You have **${sessions.length} sessions** with ${cards.length} identified cards. The newest:\n\n` +
          `| Session | Cards | Status |\n|:--|--:|:--|\n` +
          sessions
            .slice(0, 5)
            .map((s) => `| ${s.name} | ${s.counts.total} | ${s.status} |`)
            .join("\n") +
          "\n\nAsk me about their cards, prices or listings, or to analyse a folder."
        : "There are no sessions yet. Tell me a folder to analyse.",
  };
}

async function answer(chat: DemoChat, text: string, data: DemoData) {
  const push = (message: Record<string, unknown>) => {
    chat.messages.push({ id: nextId++, ...message } as ChatMessage);
    told(chat);
  };
  const end = (note?: string) => {
    if (note) chat.messages.push({ kind: "note", id: nextId++, code: note, text: "" });
    chat.running = false;
    chat.asks = null;
    told(chat);
  };
  const spent = () => {
    chat.inputTokens += 5200 + chat.messages.length * 310;
    chat.outputTokens += 140;
  };
  const step = plan(text, data);
  const [name, title, group] = step.tool;
  const call: ChatCall = { id: `call-${nextId++}`, name, title, group, arguments: step.arguments };

  await wait(900);
  if (chat.stopped) return end("stopped");
  spent();
  push({ kind: "model", text: step.say, calls: [call] });

  let allowed: boolean | null = true;
  if (group !== "read" && !(group === "run" && data.settings.chat.mode === "run")) {
    chat.asks = call.id;
    told(chat);
    allowed = await new Promise<boolean | null>((resolve) => (chat.decide = resolve));
    chat.decide = undefined;
    chat.asks = null;
  } else await wait(1100);
  if (allowed === null || chat.stopped) {
    push({ kind: "results", results: [{ id: call.id, text: STOPPED, state: "stopped", pictures: 0 }] });
    return end("stopped");
  }
  const result = allowed
    ? { id: call.id, text: JSON.stringify(step.result()), state: "done", pictures: 0 }
    : { id: call.id, text: DECLINED, state: "declined", pictures: 0 };
  push({ kind: "results", results: [result] });

  await wait(1200);
  if (chat.stopped) return end("stopped");
  spent();
  push({
    kind: "model",
    text: allowed ? step.answer() : "Then I leave it as it is. What would you like instead?",
    calls: [],
  });
  end();
}

/** The Chat page's commands; `undefined` for any other. */
export function demoChat(cmd: string, a: Record<string, unknown>, data: DemoData): unknown {
  const found = () => {
    const chat = chats.find((c) => c.id === a.id);
    if (!chat) throw "no such conversation";
    return chat;
  };
  switch (cmd) {
    case "list_chats":
      return chats.map(summary).sort((x, y) => y.updatedAt.localeCompare(x.updatedAt));
    case "get_chat":
      return view(found());
    case "send_chat": {
      const text = String(a.text ?? "").trim();
      if (!text) throw "write a message first";
      let chat: DemoChat;
      if (a.id) {
        chat = found();
        if (chat.running) throw "the assistant is still answering: wait for it, or stop it first";
      } else {
        const service = (a.service as LlmService | undefined) ?? data.settings.llm.service;
        if (!data.settings.llmKeys.includes(service))
          throw `no ${LLM_NAMES[service]} API key — add it in Settings → LLM services`;
        const typed = String(a.model ?? "").trim();
        data.settings.chat.service = service;
        data.settings.chat.model = typed;
        const now = new Date().toISOString();
        const line = text.split("\n")[0];
        chat = {
          id: `chat-${nextId++}`,
          title: line.length > 60 ? `${line.slice(0, 59)}…` : line,
          service,
          model: typed || llmModelOf(data.settings.llm, service),
          createdAt: now,
          updatedAt: now,
          inputTokens: 0,
          outputTokens: 0,
          questions: 0,
          running: false,
          asks: null,
          messages: [],
        };
        chats.push(chat);
      }
      chat.messages.push({ kind: "user", id: nextId++, text, at: new Date().toISOString() });
      chat.questions++;
      chat.running = true;
      chat.stopped = false;
      chat.updatedAt = new Date().toISOString();
      void answer(chat, text, data);
      return view(chat);
    }
    case "answer_chat": {
      const chat = found();
      if (chat.asks !== a.call || !chat.decide) throw "nothing waits for an answer here";
      chat.decide(!!a.allow);
      return null;
    }
    case "stop_chat": {
      const chat = chats.find((c) => c.id === a.id);
      if (chat?.running) {
        chat.stopped = true;
        chat.decide?.(null);
      }
      return null;
    }
    case "delete_chat": {
      const chat = found();
      chat.stopped = true;
      chat.decide?.(null);
      chats.splice(chats.indexOf(chat), 1);
      return null;
    }
    case "set_chat_mode":
      data.settings.chat.mode = a.mode === "run" ? "run" : "ask";
      return data.settings.chat.mode;
    case "delete_all_data":
      // Only what goes with it here: the demo's own answer counts and deletes the rest.
      for (const chat of chats.splice(0)) {
        chat.stopped = true;
        chat.decide?.(null);
      }
      return undefined;
    default:
      return undefined;
  }
}

/** How many conversations there are, for "Delete all data". */
export const demoChatCount = () => chats.length;
