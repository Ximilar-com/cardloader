import { beforeEach, describe, expect, it, vi } from "vitest";
import { api, type LlmModel } from "./api";
import { forgetLlmModels, loadLlmModels, matchingModels, useLlmModels } from "./llm";

const MODELS: LlmModel[] = [
  { id: "maker/reader-2-large", name: "Maker: Reader 2 Large" },
  { id: "maker/reader-2-mini", name: "Maker: Reader 2 Mini" },
  { id: "other/eye-1", name: "Other: Eye 1" },
];

describe("matchingModels", () => {
  it("takes every word, in the id or the name, in any order", () => {
    const ids = (typed: string) => matchingModels(MODELS, typed).map((m) => m.id);
    expect(ids("")).toHaveLength(3);
    expect(ids("  ")).toHaveLength(3);
    expect(ids("READER")).toEqual(["maker/reader-2-large", "maker/reader-2-mini"]);
    expect(ids("mini reader")).toEqual(["maker/reader-2-mini"]);
    expect(ids("other/eye-1")).toEqual(["other/eye-1"]);
    expect(ids("reader-9")).toEqual([]);
  });
});

describe("loadLlmModels", () => {
  beforeEach(() => forgetLlmModels("openrouter"));

  it("keeps a service's models until its key changes", async () => {
    vi.spyOn(api, "llmModels").mockResolvedValueOnce(MODELS);
    const loading = loadLlmModels("openrouter");
    expect(useLlmModels.getState().openrouter).toEqual({ loading: true, error: undefined });
    await loading;
    expect(useLlmModels.getState().openrouter).toEqual({ models: MODELS });
    forgetLlmModels("openrouter");
    expect(useLlmModels.getState().openrouter).toBeUndefined();
  });

  it("says why a service refuses, and forgets that once it answers", async () => {
    const call = vi.spyOn(api, "llmModels");
    call.mockRejectedValueOnce("the key was refused");
    await loadLlmModels("openrouter");
    expect(useLlmModels.getState().openrouter).toEqual({ error: "the key was refused" });
    call.mockResolvedValueOnce(MODELS);
    await loadLlmModels("openrouter");
    expect(useLlmModels.getState().openrouter).toEqual({ models: MODELS });
  });
});
