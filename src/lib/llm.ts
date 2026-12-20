// The models each LLM service has, read once and kept while the app runs: Settings and the dialogs suggest them, and
// reading them is also how a key is checked.

import { create } from "zustand";
import { api, errorText, type LlmModel, type LlmService } from "./api";

interface LlmModels {
  loading?: boolean;
  models?: LlmModel[];
  /** Why they can't be read, e.g. a key the service refuses. */
  error?: string;
}

export const useLlmModels = create<Partial<Record<LlmService, LlmModels>>>(() => ({}));

export async function loadLlmModels(service: LlmService): Promise<void> {
  const set = (found: LlmModels) => useLlmModels.setState({ [service]: found });
  set({ ...useLlmModels.getState()[service], loading: true, error: undefined });
  try {
    set({ models: await api.llmModels(service) });
  } catch (e) {
    set({ error: errorText(e) });
  }
}

/** After a service's key changed: what the old one found says nothing about the new one. */
export function forgetLlmModels(service: LlmService) {
  useLlmModels.setState({ [service]: undefined });
}

/** The models with every word typed in their id or name, in the service's order. */
export function matchingModels(models: LlmModel[], typed: string): LlmModel[] {
  const words = typed.toLowerCase().split(/\s+/).filter(Boolean);
  return models.filter((m) => words.every((w) => `${m.id} ${m.name}`.toLowerCase().includes(w)));
}
