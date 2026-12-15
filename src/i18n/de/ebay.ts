import type { Messages } from "..";
import type en from "../en/ebay";

const messages: Messages<typeof en> = {
  status: {
    draft: "Unveröffentlicht",
    scheduled: "Geplant",
    listed: "Gelistet",
    sold: "Verkauft",
    ended: "Beendet",
  },
  badge: {
    draft: "eBay: unveröffentlicht",
    scheduled: "eBay: geplant für {when}",
    listed: "eBay: gelistet",
    sold: "eBay: verkauft",
    ended: "eBay: beendet",
  },
  section: {
    notOnEbay: "Nicht auf eBay",
    listing: "Angebot {id}",
    draftNote: "Noch nicht auf der eBay-Website: eBay zeigt ein Angebot, sobald es veröffentlicht ist.",
    scheduledNote: "Start: {when}. Bis dahin sehen Käufer das Angebot nicht.",
    publish: "Veröffentlichen",
    reschedule: "Start ändern",
    endListing: "Angebot beenden",
    remove: "Von eBay entfernen",
  },
  list: {
    title: "Auf eBay anbieten",
    connectFirst: "Verbinde zuerst dein eBay-Konto.",
    policiesFirst:
      "Wähle zuerst deine Versand-, Zahlungs- und Rückgaberichtlinien und von wo die Karten versendet werden.",
    total: "{cards} · {total}",
    withoutPrice: { one: "{count} ohne Preis", other: "{count} ohne Preis" },
    starting: "Wird gestartet…",
    createDrafts: { one: "{count} Angebot vorbereiten", other: "{count} Angebote vorbereiten" },
    intro:
      "Jede Karte wird auf {site} als unveröffentlichtes Angebot gespeichert, mit ihren Bildern, zum Festpreis in {currency}. eBay zeigt es nirgends, bis es veröffentlicht ist, auch nicht unter deinen Entwürfen dort: Prüfe die Angebote hier und veröffentliche sie dann aus der Sitzung. Der eigene Preis einer Karte wird verwendet, wenn er in {currency} ist.",
    introSandbox:
      "Jede Karte wird in eBays Sandbox ({site}) als unveröffentlichtes Angebot gespeichert, mit ihren Bildern, zum Festpreis in {currency}. eBay zeigt es nirgends, bis es veröffentlicht ist, auch nicht unter deinen Entwürfen dort: Prüfe die Angebote hier und veröffentliche sie dann aus der Sitzung. Der eigene Preis einer Karte wird verwendet, wenn er in {currency} ist.",
    condition: "Zustand unbewerteter Karten",
    gradedNote: "Karten in einem bewerteten Slab werden mit Grader und Bewertung angeboten.",
    loadingCards: "Karten werden geladen…",
    noCards: "Noch keine erkannten Karten in dieser Sitzung.",
  },
  note: {
    sold: "Auf eBay verkauft",
    live: "Live auf eBay — ein neuer Preis gilt für das Angebot · {note}",
    draft: "Schon unveröffentlicht auf eBay — erneutes Anbieten aktualisiert das Angebot · {note}",
    scheduled: "Schon auf eBay geplant — erneutes Anbieten aktualisiert das Angebot · {note}",
    elsewhere: "Auf {site}: Entferne sie dort, um sie hier anzubieten",
  },
};
export default messages;
