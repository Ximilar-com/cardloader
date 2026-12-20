// An assistant's answer, written in Markdown, as elements (`lib/markdown.ts` reads it). Links open in the
// browser, and only web addresses are links; the address shows on hover, since the text is the model's.

import clsx from "clsx";
import { useMemo, type ReactNode } from "react";
import { parseMarkdown, type Block, type Inline } from "../lib/markdown";
import { openLink } from "../lib/open";

export default function Markdown({ text, className }: { text: string; className?: string }) {
  const blocks = useMemo(() => parseMarkdown(text), [text]);
  return <div className={clsx("space-y-2 text-sm leading-relaxed break-words", className)}>{blocks.map(block)}</div>;
}

const ALIGN = { left: "text-left", center: "text-center", right: "text-right" };

function block(b: Block, key: number): ReactNode {
  switch (b.kind) {
    case "paragraph":
      return <p key={key}>{inlines(b.children)}</p>;
    case "heading":
      return (
        <p key={key} role="heading" aria-level={b.level} className={clsx("font-semibold", b.level < 3 && "text-base")}>
          {inlines(b.children)}
        </p>
      );
    case "code":
      return (
        <pre
          key={key}
          className="overflow-x-auto rounded-md bg-slate-100 px-3 py-2 font-mono text-xs leading-normal dark:bg-slate-900"
        >
          {b.text}
        </pre>
      );
    case "rule":
      return <hr key={key} className="border-slate-200 dark:border-slate-800" />;
    case "quote":
      return (
        <blockquote key={key} className="space-y-2 border-l-2 border-slate-300 pl-3 dark:border-slate-700">
          {b.blocks.map(block)}
        </blockquote>
      );
    case "list": {
      const List = b.ordered ? "ol" : "ul";
      return (
        <List
          key={key}
          start={b.ordered ? b.start : undefined}
          className={clsx("space-y-1 pl-5", b.ordered ? "list-decimal" : "list-disc")}
        >
          {b.items.map((item, i) => (
            <li key={i}>
              {inlines(item.children)}
              {item.blocks.length > 0 && <div className="mt-1 space-y-1">{item.blocks.map(block)}</div>}
            </li>
          ))}
        </List>
      );
    }
    case "table":
      return (
        <div key={key} className="overflow-x-auto">
          <table className="text-sm">
            <thead>
              <tr className="border-b border-slate-300 dark:border-slate-700">
                {b.head.map((cell, c) => (
                  <th key={c} className={clsx("px-2.5 py-1.5 font-medium first:pl-0", ALIGN[b.align[c]])}>
                    {inlines(cell)}
                  </th>
                ))}
              </tr>
            </thead>
            <tbody>
              {b.rows.map((row, r) => (
                <tr key={r} className="border-b border-slate-100 last:border-0 dark:border-slate-800">
                  {row.map((cell, c) => (
                    <td key={c} className={clsx("px-2.5 py-1.5 align-top first:pl-0", ALIGN[b.align[c]])}>
                      {inlines(cell)}
                    </td>
                  ))}
                </tr>
              ))}
            </tbody>
          </table>
        </div>
      );
  }
}

function inlines(parts: Inline[]): ReactNode[] {
  return parts.map((part, key) => {
    switch (part.kind) {
      case "text":
        return part.text;
      case "break":
        return <br key={key} />;
      case "code":
        return (
          <code key={key} className="rounded bg-slate-100 px-1 py-0.5 font-mono text-xs dark:bg-slate-800">
            {part.text}
          </code>
        );
      case "strong":
        return (
          <strong key={key} className="font-semibold">
            {inlines(part.children)}
          </strong>
        );
      case "em":
        return <em key={key}>{inlines(part.children)}</em>;
      case "del":
        return <del key={key}>{inlines(part.children)}</del>;
      case "link":
        return (
          <a
            key={key}
            href={part.href}
            title={part.href}
            className="text-accent underline dark:text-blue-400"
            onClick={(e) => {
              e.preventDefault();
              void openLink(part.href);
            }}
          >
            {inlines(part.children)}
          </a>
        );
    }
  });
}
