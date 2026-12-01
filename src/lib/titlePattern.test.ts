import { describe, expect, it } from "vitest";
import {
  type Removed,
  fieldsIn,
  leftOutOf,
  patternFromFields,
  patternOf,
  piecesOf,
  putBack,
  unknownParts,
  withRemoved,
  wordsOf,
} from "./titlePattern";

describe("title patterns", () => {
  it("splits a word into the user's text and parts", () => {
    expect(piecesOf("#{number}")).toEqual([{ text: "#" }, { field: "number", key: "number" }]);
    expect(piecesOf("({{Team}})")).toEqual([{ text: "(" }, { field: "team", key: "Team" }, { text: ")" }]);
    expect(piecesOf("{hologram}")).toEqual([{ field: null, key: "hologram" }]);
    expect(piecesOf("Auto")).toEqual([{ text: "Auto" }]);
    expect(piecesOf("{open")).toEqual([{ text: "{open" }]);
  });

  it("reads the parts a pattern names, and the names no part has", () => {
    const pattern = "  {name} {year}  Auto {printRun} {hologram} #{number} {name} ";
    expect(wordsOf(pattern)).toHaveLength(7);
    expect(fieldsIn(pattern)).toEqual(["name", "year", "printRun", "number"]);
    expect(unknownParts(pattern)).toEqual(["hologram"]);
  });

  it("puts a removed word back where it was", () => {
    const set = { word: "{set}", before: ["{name}", "{year}"] };
    expect(putBack(["{name}", "{year}", "#{number}"], set)).toEqual(["{name}", "{year}", "{set}", "#{number}"]);
    // The word before it is gone too, or all of them, or the others were moved.
    expect(putBack(["{name}", "#{number}"], set)).toEqual(["{name}", "{set}", "#{number}"]);
    expect(putBack(["#{number}"], set)).toEqual(["{set}", "#{number}"]);
    expect(putBack(["#{number}", "{name}"], set)).toEqual(["#{number}", "{name}", "{set}"]);
    expect(putBack([], set)).toEqual(["{set}"]);
  });

  it("gives every word its place back, in whatever order they go and come", () => {
    const start = wordsOf("{name} {year} | {set} #{number}");
    const orders = (list: string[]): string[][] =>
      list.length ? list.flatMap((w) => orders(list.filter((o) => o !== w)).map((rest) => [w, ...rest])) : [[]];
    const wrong: string[] = [];
    for (const out of orders(start))
      for (const back of orders(start)) {
        let words = start;
        let removed: Removed[] = [];
        for (const w of out) {
          const at = words.indexOf(w);
          removed = withRemoved(words, at, removed);
          words = words.filter((_, i) => i !== at);
        }
        for (const w of back)
          words = putBack(
            words,
            removed.find((r) => r.word === w)!,
          );
        if (words.join(" ") !== start.join(" ")) wrong.push(`${out.join(" ")} / ${back.join(" ")}: ${words.join(" ")}`);
      }
    expect(wrong).toEqual([]);
  });

  it("offers what was removed, then the parts a pattern doesn't have", () => {
    const words = wordsOf("{name} {year}");
    const own = { word: "Auto", before: words };
    const number = { word: "#{number}", before: words };
    const left = leftOutOf(words, [own, number]);
    expect(left.slice(0, 2)).toEqual([own, number]);
    // Every part is in the pattern or offered, once.
    const offered = fieldsIn(left.map((l) => l.word).join(" "));
    expect(left).toHaveLength(12);
    expect(offered).toHaveLength(11);
    expect(putBack(words, left[2])).toEqual(["{name}", "{year}", left[2].word]);
    // Back in the pattern, as written or inside another word, it isn't offered any more.
    const back = leftOutOf(wordsOf("{name} Auto No.{number}"), [own, number]).map((l) => l.word);
    expect(back).not.toContain("Auto");
    expect(back).not.toContain("#{number}");
    // A removed word of two parts, one of them in use again: the other one is offered alone.
    const pair = { word: "{serial}/{team}", before: [] };
    const one = leftOutOf(["{serial}"], [pair]).map((l) => l.word);
    expect(one).not.toContain(pair.word);
    expect(one).toContain("{team}");
  });

  it("writes an older template's parts as a pattern", () => {
    expect(patternFromFields(["year", "name", "number", "name"])).toBe("{year} {name} #{number}");
    expect(patternOf({ fields: ["name"], pattern: "" })).toBe("{name}");
    expect(patternOf({ fields: ["name"], pattern: "{name} RC" })).toBe("{name} RC");
  });
});
