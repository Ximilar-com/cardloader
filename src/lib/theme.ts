/** The app's look: "" follows the computer's, or the user's choice (`settings.theme`). Dark styles are Tailwind's
 * `dark:` variants, which `index.css` ties to the `dark` class this file puts on the root element. */
export type Theme = "" | "light" | "dark";

/** Anything unknown (a value of a newer version) reads as the computer's. */
export function themeOf(value: string | null | undefined): Theme {
  return value === "light" || value === "dark" ? value : "";
}

/** The last look shown, so the window opens in it instead of turning dark once the settings have arrived. */
const KEY = "cardloader.theme";

const system =
  typeof window !== "undefined" && window.matchMedia ? window.matchMedia("(prefers-color-scheme: dark)") : null;
let chosen: Theme = "";

function remembered(): Theme {
  try {
    return themeOf(localStorage.getItem(KEY));
  } catch {
    return "";
  }
}

function show() {
  if (typeof document === "undefined") return;
  const dark = chosen === "dark" || (chosen === "" && !!system?.matches);
  document.documentElement.classList.toggle("dark", dark);
}

/** Shows the app in this look from now on. */
export function applyTheme(value: string | null | undefined) {
  chosen = themeOf(value);
  try {
    localStorage.setItem(KEY, chosen);
  } catch {
    // Without storage the window opens in the computer's look until the settings arrive.
  }
  show();
}

// The computer changing between light and dark is followed while the choice is the computer's.
system?.addEventListener("change", show);
chosen = remembered();
show();
