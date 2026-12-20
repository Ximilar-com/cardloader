// The Markdown an assistant's answer is written in, read into blocks the Chat page renders as React elements:
// paragraphs, headings, lists, tables, quotes, code, and bold, italic, struck, code and links inside a line.
// What isn't one of those stays the text it is, so nothing a model writes (or was made to write by a card's name)
// becomes markup: there is no HTML here, and no picture, which would be fetched from wherever it points.

export type Inline =
  | { kind: "text"; text: string }
  | { kind: "code"; text: string }
  | { kind: "strong" | "em" | "del"; children: Inline[] }
  | { kind: "link"; href: string; children: Inline[] }
  | { kind: "break" };

export interface ListItem {
  children: Inline[];
  /** Lists inside the item. */
  blocks: Block[];
}

export type Align = "left" | "center" | "right";

export type Block =
  | { kind: "paragraph"; children: Inline[] }
  | { kind: "heading"; level: number; children: Inline[] }
  | { kind: "code"; text: string }
  | { kind: "list"; ordered: boolean; start: number; items: ListItem[] }
  | { kind: "table"; head: Inline[][]; align: Align[]; rows: Inline[][][] }
  | { kind: "quote"; blocks: Block[] }
  | { kind: "rule" };

const FENCE = /^\s*(```|~~~)/;
const HEADING = /^\s{0,3}(#{1,6})\s+(.*?)\s*#*\s*$/;
const RULE = /^\s{0,3}([-*_])(\s*\1){2,}\s*$/;
const ITEM = /^(\s*)([-*+]|\d{1,9}[.)])\s+(.*)$/;
const QUOTE = /^\s{0,3}>\s?(.*)$/;
const DIVIDER = /^\s*\|?\s*:?-+:?\s*(\|\s*:?-+:?\s*)*\|?\s*$/;

/** Only links that open a web page are links; anything else (`javascript:`, `file:`) stays text. */
const WEB = /^https?:\/\/[^\s<>"]+$/i;

export function parseMarkdown(text: string): Block[] {
  return blocks(text.replace(/\r\n?/g, "\n").split("\n"));
}

function blocks(lines: string[]): Block[] {
  const out: Block[] = [];
  let i = 0;
  while (i < lines.length) {
    const line = lines[i];
    if (!line.trim()) {
      i++;
      continue;
    }
    const fence = FENCE.exec(line);
    if (fence) {
      const body: string[] = [];
      i++;
      // A fence left open (an answer cut short) runs to the end.
      while (i < lines.length && !lines[i].trim().startsWith(fence[1])) body.push(lines[i++]);
      i++;
      out.push({ kind: "code", text: body.join("\n") });
      continue;
    }
    const heading = HEADING.exec(line);
    if (heading) {
      out.push({ kind: "heading", level: heading[1].length, children: inline(heading[2]) });
      i++;
      continue;
    }
    if (RULE.test(line)) {
      out.push({ kind: "rule" });
      i++;
      continue;
    }
    if (line.includes("|") && i + 1 < lines.length && DIVIDER.test(lines[i + 1]) && lines[i + 1].includes("-")) {
      const head = cells(line);
      const align = cells(lines[i + 1]).map(alignOf);
      const rows: Inline[][][] = [];
      i += 2;
      while (i < lines.length && lines[i].trim() && lines[i].includes("|")) {
        const row = cells(lines[i++]);
        // As wide as the head: a short row is filled, a long one cut.
        rows.push(head.map((_, c) => inline(row[c] ?? "")));
      }
      out.push({
        kind: "table",
        head: head.map((c) => inline(c)),
        align: head.map((_, c) => align[c] ?? "left"),
        rows,
      });
      continue;
    }
    if (QUOTE.test(line)) {
      const body: string[] = [];
      while (i < lines.length && QUOTE.test(lines[i])) body.push(QUOTE.exec(lines[i++])![1]);
      out.push({ kind: "quote", blocks: blocks(body) });
      continue;
    }
    if (ITEM.test(line)) {
      const body: string[] = [];
      // The list runs while its lines are items or belong to one (indented), over single empty lines too.
      while (i < lines.length) {
        const here = lines[i];
        if (!here.trim()) {
          const next = lines[i + 1];
          if (next === undefined || !(ITEM.test(next) || /^\s+\S/.test(next))) break;
        } else if (!ITEM.test(here) && !/^\s+\S/.test(here)) break;
        body.push(here);
        i++;
      }
      out.push(list(body));
      continue;
    }
    const body: string[] = [];
    while (i < lines.length && lines[i].trim() && !starts(lines, i)) body.push(lines[i++].trim());
    // Never empty: the first line is no block start, or the branches above would have taken it.
    out.push({ kind: "paragraph", children: inline(body.join("\n")) });
  }
  return out;
}

/** Whether another kind of block starts at this line, which ends a paragraph. */
function starts(lines: string[], i: number): boolean {
  const line = lines[i];
  if (FENCE.test(line) || HEADING.test(line) || RULE.test(line) || QUOTE.test(line) || ITEM.test(line)) return true;
  return line.includes("|") && i + 1 < lines.length && DIVIDER.test(lines[i + 1]) && lines[i + 1].includes("-");
}

function list(lines: string[]): Block {
  const first = ITEM.exec(lines[0])!;
  const indent = first[1].length;
  const ordered = /\d/.test(first[2]);
  const items: { text: string[]; inner: string[] }[] = [];
  for (const line of lines) {
    const item = ITEM.exec(line);
    if (item && item[1].length <= indent + 1) items.push({ text: [item[3]], inner: [] });
    else if (!items.length) continue;
    else if (item || items[items.length - 1].inner.length) items[items.length - 1].inner.push(line);
    else if (line.trim()) items[items.length - 1].text.push(line.trim());
  }
  return {
    kind: "list",
    ordered,
    start: ordered ? Number.parseInt(first[2], 10) : 1,
    items: items.map((item) => ({ children: inline(item.text.join("\n")), blocks: blocks(item.inner) })),
  };
}

/** A table row's cells; `\|` is a bar inside one. */
function cells(line: string): string[] {
  const row = line.trim().replace(/^\|/, "").replace(/\|$/, "");
  const out: string[] = [];
  let cell = "";
  for (let i = 0; i < row.length; i++) {
    if (row[i] === "\\" && row[i + 1] === "|") {
      cell += "|";
      i++;
    } else if (row[i] === "|") {
      out.push(cell.trim());
      cell = "";
    } else cell += row[i];
  }
  out.push(cell.trim());
  return out;
}

function alignOf(divider: string): Align {
  const right = divider.endsWith(":");
  if (divider.startsWith(":") && right) return "center";
  return right ? "right" : "left";
}

const WORD = /[\p{L}\p{N}]/u;

/** The marks inside a line. One that doesn't close, or wouldn't mark anything, is the characters it is. */
export function inline(text: string): Inline[] {
  const out: Inline[] = [];
  let plain = "";
  const flush = () => {
    if (plain) out.push({ kind: "text", text: plain });
    plain = "";
  };
  let i = 0;
  while (i < text.length) {
    const ch = text[i];
    if (ch === "\n") {
      flush();
      out.push({ kind: "break" });
      i++;
      continue;
    }
    if (ch === "\\" && i + 1 < text.length && /[\\`*_~[\](){}#+\-.!|>]/.test(text[i + 1])) {
      plain += text[i + 1];
      i += 2;
      continue;
    }
    if (ch === "`") {
      const ticks = /^`+/.exec(text.slice(i))![0];
      const end = text.indexOf(ticks, i + ticks.length);
      if (end > 0) {
        flush();
        out.push({ kind: "code", text: text.slice(i + ticks.length, end).trim() });
        i = end + ticks.length;
        continue;
      }
    }
    if (ch === "[") {
      const link = /^\[([^\]\n]+)\]\(([^)\s]+)\)/.exec(text.slice(i));
      if (link && WEB.test(link[2])) {
        flush();
        out.push({ kind: "link", href: link[2], children: inline(link[1]) });
        i += link[0].length;
        continue;
      }
    }
    if (ch === "*" || ch === "_" || ch === "~") {
      const marked = mark(text, i);
      if (marked) {
        flush();
        out.push({ kind: marked.kind, children: inline(marked.inner) });
        i = marked.end;
        continue;
      }
    }
    plain += ch;
    i++;
  }
  flush();
  return out;
}

/** `**bold**`, `*italic*`, `~~struck~~` (and `__`, `_`) starting at `i`, if it closes on the same line. */
function mark(text: string, i: number): { kind: "strong" | "em" | "del"; inner: string; end: number } | null {
  const ch = text[i];
  const double = text[i + 1] === ch;
  if (ch === "~" && !double) return null;
  const open = double ? ch + ch : ch;
  const from = i + open.length;
  // snake_case and 2*3 aren't marks: an underscore inside a word never opens or closes one.
  if (ch === "_" && i > 0 && WORD.test(text[i - 1])) return null;
  if (from >= text.length || /\s/.test(text[from])) return null;
  for (let end = text.indexOf(open, from + 1); end > 0; end = text.indexOf(open, end + 1)) {
    // "***both***": the bold closes with the last two of the run, and the italic is inside it.
    if (double) while (text[end + 2] === ch) end++;
    const inner = text.slice(from, end);
    if (inner.includes("\n")) return null;
    if (/\s/.test(text[end - 1])) continue;
    // A row of stars marks nothing.
    if ([...inner].every((c) => c === ch)) continue;
    // "*a **b** c*": the italic doesn't close at the bold's stars.
    if (!double && text[end + 1] === ch && text[end - 1] !== ch) continue;
    if (ch === "_" && end + open.length < text.length && WORD.test(text[end + open.length])) continue;
    return { kind: ch === "~" ? "del" : double ? "strong" : "em", inner, end: end + open.length };
  }
  return null;
}
