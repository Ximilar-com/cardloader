import { describe, expect, it } from "vitest";
import { inline, parseMarkdown, type Block, type Inline } from "./markdown";

/** The text of inline parts, marks written as tags, to compare at a glance. */
function flat(parts: Inline[]): string {
  return parts
    .map((p) => {
      switch (p.kind) {
        case "text":
          return p.text;
        case "code":
          return `<code>${p.text}</code>`;
        case "break":
          return "<br>";
        case "link":
          return `<a ${p.href}>${flat(p.children)}</a>`;
        default:
          return `<${p.kind}>${flat(p.children)}</${p.kind}>`;
      }
    })
    .join("");
}

const kinds = (blocks: Block[]) => blocks.map((b) => b.kind);

describe("inline", () => {
  it("reads bold, italic, struck, code and links", () => {
    expect(flat(inline("**Charizard ex** is worth *about* `$120`, ~~not $90~~"))).toBe(
      "<strong>Charizard ex</strong> is worth <em>about</em> <code>$120</code>, <del>not $90</del>",
    );
    expect(flat(inline("__bold__ and _italic_ and ***both***"))).toBe(
      "<strong>bold</strong> and <em>italic</em> and <strong><em>both</em></strong>",
    );
    expect(flat(inline("see [the listing](https://www.ebay.com/itm/1) now"))).toBe(
      "see <a https://www.ebay.com/itm/1>the listing</a> now",
    );
  });

  it("leaves what is no mark as it is", () => {
    expect(flat(inline("next_cards_to_price and 2 * 3 * 4"))).toBe("next_cards_to_price and 2 * 3 * 4");
    expect(flat(inline("a **bold that never ends"))).toBe("a **bold that never ends");
    expect(flat(inline("5 stars: *****"))).toBe("5 stars: *****");
    expect(flat(inline("\\*not italic\\*"))).toBe("*not italic*");
    expect(flat(inline("`code with **stars**`"))).toBe("<code>code with **stars**</code>");
  });

  it("makes a link only of a web address, and nothing of a picture", () => {
    expect(flat(inline("[click](javascript:alert(1))"))).toBe("[click](javascript:alert(1))");
    expect(flat(inline("[file](file:///etc/passwd)"))).toBe("[file](file:///etc/passwd)");
    // The address is shown, not fetched.
    expect(flat(inline("![x](https://evil.example/p.png?d=secret)"))).toBe(
      "!<a https://evil.example/p.png?d=secret>x</a>",
    );
    expect(flat(inline("<img src=x onerror=alert(1)>"))).toBe("<img src=x onerror=alert(1)>");
  });

  it("keeps line breaks", () => {
    expect(flat(inline("one\ntwo"))).toBe("one<br>two");
  });
});

describe("parseMarkdown", () => {
  it("reads an answer with a heading, a list and a table", () => {
    const blocks = parseMarkdown(
      [
        "## Your last session",
        "",
        "It has **12 cards**:",
        "",
        "- 10 identified",
        "  - 2 with low confidence",
        "- 2 failed",
        "",
        "| Card | Price |",
        "|:-----|------:|",
        "| Charizard ex | $120.00 |",
        "| Pikachu \\| promo | $4.50 | extra |",
        "",
        "Total: $124.50",
      ].join("\n"),
    );
    expect(kinds(blocks)).toEqual(["heading", "paragraph", "list", "table", "paragraph"]);
    const [heading, , list, table] = blocks;
    expect(heading).toMatchObject({ kind: "heading", level: 2 });
    if (list.kind !== "list" || table.kind !== "table") throw new Error("not read");
    expect(list.ordered).toBe(false);
    expect(list.items.map((item) => flat(item.children))).toEqual(["10 identified", "2 failed"]);
    expect(kinds(list.items[0].blocks)).toEqual(["list"]);
    expect(table.align).toEqual(["left", "right"]);
    expect(table.head.map(flat)).toEqual(["Card", "Price"]);
    expect(table.rows.map((row) => row.map(flat))).toEqual([
      ["Charizard ex", "$120.00"],
      ["Pikachu | promo", "$4.50"],
    ]);
  });

  it("reads numbered lists, quotes, rules and code", () => {
    const blocks = parseMarkdown('3. third\n4. fourth\n\n> quoted\n> twice\n\n---\n\n```json\n{"a": 1}\n```\nafter');
    expect(kinds(blocks)).toEqual(["list", "quote", "rule", "code", "paragraph"]);
    expect(blocks[0]).toMatchObject({ ordered: true, start: 3 });
    expect(blocks[3]).toEqual({ kind: "code", text: '{"a": 1}' });
  });

  it("takes a fence left open to the end, and a bar in a sentence as a sentence", () => {
    expect(parseMarkdown("```\nlet a = 1;")).toEqual([{ kind: "code", text: "let a = 1;" }]);
    expect(kinds(parseMarkdown("a | b\nnot a table"))).toEqual(["paragraph"]);
    expect(parseMarkdown("")).toEqual([]);
  });
});
