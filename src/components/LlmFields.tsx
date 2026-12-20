// Which LLM service and model read the cards: the fields of the New session and Add to cards dialogs, and the model
// input they share with Settings. A model is typed or picked: the service's list is read when it is opened, and a
// model the list leaves out (released today, or not known to read pictures) can still be named.

import clsx from "clsx";
import { ChevronDown } from "lucide-react";
import { useEffect, useId, useRef, useState, type KeyboardEvent } from "react";
import { useT } from "../i18n";
import type { LlmService, LlmSettings } from "../lib/api";
import { LLM_NAMES, LLM_SERVICES, llmModelOf } from "../lib/format";
import { loadLlmModels, matchingModels, useLlmModels } from "../lib/llm";
import Select, { useList, type SelectOption } from "./Select";

/** What Settings say of the services: the default one, each one's model, and which have a key. */
export interface LlmSetup {
  settings: LlmSettings;
  keys: LlmService[];
}

/** The services, those without a key marked. */
export function useLlmServiceOptions(keys: LlmService[]): SelectOption<LlmService>[] {
  const t = useT();
  return LLM_SERVICES.map((value) => ({
    value,
    label: LLM_NAMES[value],
    hint: keys.includes(value) ? undefined : t("newSession.llm.noKey"),
  }));
}

/** Service and model for the LLM tasks of a session: two cells of the dialogs' grid, the model's as wide as the
 * grid. An empty model is the one of Settings. */
export default function LlmFields({
  setup,
  service,
  model,
  onChange,
}: {
  setup: LlmSetup | null;
  service: LlmService;
  model: string;
  onChange: (service: LlmService, model: string) => void;
}) {
  const t = useT();
  const id = useId();
  const options = useLlmServiceOptions(setup?.keys ?? LLM_SERVICES);
  return (
    <>
      <div>
        <label className="label">{t("newSession.llm.service")}</label>
        <Select
          value={service}
          // A model is one service's: another service starts with its own.
          onChange={(s) => onChange(s, "")}
          options={options}
          aria-label={t("newSession.llm.service")}
        />
      </div>
      <div className="col-span-2">
        <label className="label" htmlFor={id}>
          {t("newSession.model")}
        </label>
        <LlmModelInput
          id={id}
          service={service}
          keyed={!!setup?.keys.includes(service)}
          value={model}
          onChange={(m) => onChange(service, m)}
          placeholder={setup ? t("newSession.llm.fromSettings", { model: llmModelOf(setup.settings, service) }) : ""}
        />
      </div>
    </>
  );
}

/** A model's id, typed or picked from the service's models. */
export function LlmModelInput({
  id,
  service,
  keyed,
  value,
  onChange,
  placeholder,
}: {
  id: string;
  service: LlmService;
  /** Whether the service has a key: without one only OpenRouter tells its models. */
  keyed: boolean;
  value: string;
  onChange: (model: string) => void;
  placeholder?: string;
}) {
  const t = useT();
  const found = useLlmModels((s) => s[service]);
  const field = useRef<HTMLDivElement>(null);
  const input = useRef<HTMLInputElement>(null);
  const list = useRef<HTMLDivElement>(null);
  const { open, style, show, hide } = useList(field, list);
  const [active, setActive] = useState(-1);
  // What was typed since the list opened narrows it; the model in the field when it opens doesn't.
  const [typed, setTyped] = useState("");
  const listId = useId();
  const canList = keyed || service === "openrouter";
  const shown = matchingModels(found?.models ?? [], typed);

  useEffect(() => {
    if (open) list.current?.querySelector(`[data-index="${active}"]`)?.scrollIntoView({ block: "nearest" });
  }, [open, active]);

  const showList = () => {
    if (!canList) return;
    if (!found?.models && !found?.loading) void loadLlmModels(service);
    setTyped("");
    setActive((found?.models ?? []).findIndex((m) => m.id === value.trim()));
    show(found?.models?.length ?? 8);
  };
  const pick = (model: string) => {
    onChange(model);
    hide();
    input.current?.focus();
  };
  const onKey = (e: KeyboardEvent) => {
    if (e.key === "ArrowDown" || e.key === "ArrowUp") {
      e.preventDefault();
      if (!open) return showList();
      setActive((a) => Math.max(0, Math.min(shown.length - 1, a + (e.key === "ArrowDown" ? 1 : -1))));
    } else if (open && e.key === "Enter" && shown[active]) {
      e.preventDefault();
      pick(shown[active].id);
    } else if (open && e.key === "Tab") {
      hide();
    }
  };

  return (
    <div ref={field} className="relative">
      <input
        ref={input}
        id={id}
        className={clsx("input font-mono", canList && "pr-9")}
        value={value}
        placeholder={placeholder}
        autoComplete="off"
        autoCorrect="off"
        autoCapitalize="off"
        spellCheck={false}
        onChange={(e) => {
          onChange(e.target.value);
          if (canList && !open) showList();
          setTyped(e.target.value);
          setActive(-1);
        }}
        onKeyDown={onKey}
        role="combobox"
        aria-autocomplete="list"
        aria-expanded={open}
        aria-controls={open ? listId : undefined}
      />
      {canList && (
        <button
          type="button"
          // The field keeps the focus, so the arrow keys go on in the list.
          onMouseDown={(e) => e.preventDefault()}
          onClick={() => {
            input.current?.focus();
            if (open) hide();
            else showList();
          }}
          tabIndex={-1}
          aria-label={t("newSession.llm.showModels")}
          title={t("newSession.llm.showModels")}
          className="absolute inset-y-0 right-0 flex w-9 items-center justify-center"
        >
          <ChevronDown className={clsx("h-4 w-4 text-icon transition-transform", open && "rotate-180")} />
        </button>
      )}
      {open && (found?.loading || found?.error || shown.length > 0) && (
        <div
          ref={list}
          id={listId}
          role="listbox"
          className="card fixed z-50 overflow-y-auto py-1 shadow-lg"
          style={style}
          onMouseDown={(e) => e.preventDefault()}
        >
          {found?.loading && <p className="px-2.5 py-1.5 text-sm text-faint">{t("common.loading")}</p>}
          {found?.error && <p className="px-2.5 py-1.5 text-sm text-red-600 dark:text-red-400">{found.error}</p>}
          {shown.map((m, i) => (
            <div
              key={m.id}
              data-index={i}
              role="option"
              aria-selected={m.id === value.trim()}
              className={clsx(
                "flex cursor-default items-baseline gap-2 px-2.5 py-1.5 text-sm",
                i === active && "bg-slate-100 dark:bg-slate-800",
              )}
              onMouseEnter={() => setActive(i)}
              onClick={() => pick(m.id)}
            >
              <span className="shrink-0 font-mono">{m.id}</span>
              {m.name !== m.id && <span className="min-w-0 truncate text-xs text-faint">{m.name}</span>}
            </div>
          ))}
        </div>
      )}
    </div>
  );
}
