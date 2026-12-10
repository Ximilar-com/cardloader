import { afterEach, describe, expect, it, vi } from "vitest";

/** A browser as far as theme.ts looks at one: the computer's look, the root element's classes, the storage. */
function browser(computerIsDark: boolean, stored: Record<string, string> = {}) {
  const classes = new Set<string>();
  const listeners: (() => void)[] = [];
  const media = {
    matches: computerIsDark,
    addEventListener: (_: string, f: () => void) => listeners.push(f),
  };
  vi.stubGlobal("window", { matchMedia: () => media });
  vi.stubGlobal("document", {
    documentElement: {
      classList: { toggle: (name: string, on: boolean) => (on ? classes.add(name) : classes.delete(name)) },
    },
  });
  vi.stubGlobal("localStorage", {
    getItem: (key: string) => stored[key] ?? null,
    setItem: (key: string, value: string) => void (stored[key] = value),
  });
  return {
    dark: () => classes.has("dark"),
    stored,
    /** The computer changes its look. */
    turn: (dark: boolean) => {
      media.matches = dark;
      listeners.forEach((f) => f());
    },
  };
}

async function load() {
  vi.resetModules();
  return import("./theme");
}

afterEach(() => vi.unstubAllGlobals());

describe("theme", () => {
  it("follows the computer until the user chooses", async () => {
    const page = browser(true);
    const { applyTheme } = await load();
    expect(page.dark()).toBe(true);
    page.turn(false);
    expect(page.dark()).toBe(false);

    applyTheme("dark");
    expect(page.dark()).toBe(true);
    page.turn(true);
    applyTheme("light");
    expect(page.dark()).toBe(false);
    // The computer's look no longer matters.
    page.turn(false);
    page.turn(true);
    expect(page.dark()).toBe(false);

    applyTheme("");
    expect(page.dark()).toBe(true);
    page.turn(false);
    expect(page.dark()).toBe(false);
  });

  it("opens in the look it was last shown in", async () => {
    const page = browser(false, { "cardloader.theme": "dark" });
    const { applyTheme } = await load();
    expect(page.dark()).toBe(true);
    applyTheme("light");
    expect(page.stored["cardloader.theme"]).toBe("light");
    browser(true, page.stored);
    await load();
    expect(page.dark()).toBe(false);
  });

  it("reads what it doesn't know as the computer's", async () => {
    const page = browser(true, { "cardloader.theme": "sepia" });
    const { applyTheme, themeOf } = await load();
    expect(page.dark()).toBe(true);
    applyTheme("solarized");
    expect(page.dark()).toBe(true);
    expect(page.stored["cardloader.theme"]).toBe("");
    expect([themeOf("dark"), themeOf("light"), themeOf(""), themeOf(null), themeOf("Dark")]).toEqual([
      "dark",
      "light",
      "",
      "",
      "",
    ]);
  });

  it("works where there is no page", async () => {
    const { applyTheme } = await load();
    expect(() => applyTheme("dark")).not.toThrow();
  });
});
