import { openPath, openUrl, revealItemInDir } from "@tauri-apps/plugin-opener";
import { toastError } from "../components/Toast";

// Opening outside the app goes through Tauri's opener, which refuses what the capabilities don't allow: a refusal
// says why instead of the click doing nothing.

/** A web page in the default browser. */
export const openLink = (url: string) => openUrl(url).catch(toastError);

// A browser opened from the app sends no referrer, so without UTMs a visit to Ximilar counts as Direct in Google
// Analytics. `placement` says where in the app the link sits.
const utm = (placement: string) =>
  `utm_source=cardloader-app&utm_medium=app&utm_campaign=cross-site&utm_content=${placement}`;
/** Ximilar's website. */
export const ximilarWebsite = (placement: string) => `https://www.ximilar.com/?${utm(placement)}`;
/** The Ximilar App's sign-in page: the bare app URL redirects to it and drops the UTMs on the way. */
export const ximilarApp = (placement: string) => `https://app.ximilar.com/login?${utm(placement)}`;
/** A Cards Cloud session in the Ximilar App. Signed out, the App shows its sign-in first and then the session; the
 * UTMs are lost on that way round. */
export const ximilarCardsCloudSession = (id: string, placement: string) =>
  `https://app.ximilar.com/cards-cloud/sessions/${encodeURIComponent(id)}?${utm(placement)}`;
/** Cards Cloud in the Ximilar App, through its sign-in page, which goes straight on when the user is signed in. */
export const ximilarCardsCloud = (placement: string) =>
  `https://app.ximilar.com/login?open=cards-cloud&${utm(placement)}`;
/** The Ximilar App's sign-up form. */
export const ximilarSignUp = (placement: string) => `https://app.ximilar.com/login?tab=newuser&${utm(placement)}`;
/** A file or folder in its default app. */
export const openFile = (path: string) => openPath(path).catch(toastError);
/** A file shown in its folder. */
export const reveal = (path: string) => revealItemInDir(path).catch(toastError);
