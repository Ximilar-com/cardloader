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
      "Jede Karte wird auf {site} als unveröffentlichtes Angebot gespeichert, mit ihren Bildern, zum Festpreis in {currency}. eBay zeigt es nirgends, bis es veröffentlicht ist, auch nicht unter deinen Entwürfen dort: Prüfe die Angebote hier und veröffentliche sie dann aus der Sitzung oder auf der Seite „Marktplätze“. Der eigene Preis einer Karte wird verwendet, wenn er in {currency} ist.",
    introSandbox:
      "Jede Karte wird in eBays Sandbox ({site}) als unveröffentlichtes Angebot gespeichert, mit ihren Bildern, zum Festpreis in {currency}. eBay zeigt es nirgends, bis es veröffentlicht ist, auch nicht unter deinen Entwürfen dort: Prüfe die Angebote hier und veröffentliche sie dann aus der Sitzung oder auf der Seite „Marktplätze“. Der eigene Preis einer Karte wird verwendet, wenn er in {currency} ist.",
    condition: "Zustand unbewerteter Karten",
    gradedNote: "Karten in einem bewerteten Slab werden mit Grader und Bewertung angeboten.",
    loadingCards: "Karten werden geladen…",
    noCards: "Noch keine erkannten Karten in dieser Sitzung.",
    conditionOwn: "Wie für jede Karte gewählt",
    conditionOwnHint: "der Zustand aus ihren Angebotsoptionen, sonst Near Mint or better",
  },
  note: {
    sold: "Auf eBay verkauft",
    live: "Live auf eBay — ein neuer Preis gilt für das Angebot · {note}",
    draft: "Schon unveröffentlicht auf eBay — erneutes Anbieten aktualisiert das Angebot · {note}",
    scheduled: "Schon auf eBay geplant — erneutes Anbieten aktualisiert das Angebot · {note}",
    elsewhere: "Auf {site}: Entferne sie dort, um sie hier anzubieten",
  },
  state: {
    error: "Fehler",
    changed: "Geändert",
    changedHint:
      "Hier geändert, seit eBay dieses Angebot bekommen hat. „Auf eBay aktualisieren“ sendet die Änderungen; beim Veröffentlichen eines unveröffentlichten Angebots werden sie zuerst gesendet.",
  },
  options: {
    open: "Angebotsoptionen",
    title: {
      one: "Optionen für {count} Angebot",
      other: "Optionen für {count} Angebote",
    },
    titleOne: "Angebotsoptionen von #{seq}",
    hint: "Wird in Cardloader gespeichert. Ein Angebot, das schon auf eBay ist, wird als „geändert“ markiert, bis du es dort aktualisierst; ein unveröffentlichtes wird beim Veröffentlichen zuerst aktualisiert.",
    keep: "Unverändert lassen",
    done: {
      one: "{count} Angebot geändert",
      other: "{count} Angebote geändert",
    },
    none: "Nichts geändert",
    price: {
      label: "Preis ({currency})",
      set: "Ein Preis",
      percent: "Aus dem Preis der Karte",
      percentOf: "<field></field> % des Kartenpreises",
      change: "Erhöhen oder senken",
      changeBy: "um <field></field> % (−10 senkt ihn)",
      skipped: {
        one: "{count} Karte hat keinen Preis in {currency} als Ausgangswert und bleibt unverändert",
        other: "{count} Karten haben keinen Preis in {currency} als Ausgangswert und bleiben unverändert",
      },
    },
    condition: {
      label: "Zustand (ungradet)",
      note: "Beschreibung",
      notePlaceholder: "Ein paar Worte zum Zustand, z. B. leichte Weißstellen auf der Rückseite",
    },
    offers: {
      label: "Preisvorschlag",
      off: "Aus",
      on: "An",
      none: "Keine Preisvorschläge",
      allowed: "Käufer können Preise vorschlagen",
      accept: "Sofort annehmen ab <field></field> % des Preises",
      acceptLabel: "Anteil des Preises, ab dem sofort angenommen wird",
      decline: "Sofort ablehnen unter <field></field> % des Preises",
      declineLabel: "Anteil des Preises, unter dem abgelehnt wird",
      hint: "1 bis 99, der zweite Wert kleiner als der erste. Ein leeres Feld überlässt dir diese Preisvorschläge.",
      accepts: "Preisvorschläge ab {amount} ({percent} %) werden sofort angenommen.",
      declines: "Preisvorschläge unter {amount} ({percent} %) werden sofort abgelehnt.",
      asks: "Die übrigen Preisvorschläge beantwortest du selbst.",
    },
    shipping: {
      label: "Versandbedingungen",
      usual: "Wie in den Einstellungen",
      failed: "Deine Versandbedingungen konnten nicht von eBay gelesen werden: {error}",
    },
    specifics: {
      label: "Artikelmerkmale",
      language: "Sprache",
      country: "Ursprungsland",
      autographed: "Mit Autogramm",
      vintage: "Vintage",
      notSaid: "Keine Angabe",
      byFeatures: "Nach den Merkmalen der Karte",
      hint: "Für Sammelkarten und Sportkarten; eBay erhält sie in der Sprache der jeweiligen Seite. Der Hersteller ist die Marke der Karte, und eine Karte, deren Merkmale „Auto“ nennen, wird als signiert angeboten: Beides änderst du mit „Bearbeiten…“.",
    },
    description: {
      label: "Angebotsbeschreibung",
      own: "Diesen Angeboten eine eigene Beschreibung geben",
      kept: "Jedes Angebot behält seine Beschreibung.",
      placeholder: "Leer lassen für die Beschreibung, die jedes Angebot bekommt (Einstellungen › Verkaufen)",
    },
    sku: {
      label: "Bestandseinheit (SKU)",
      automatic: "Automatisch",
      hint: "eBay speichert diese Kennung mit dem Angebot und zeigt sie nur dir. Ein Angebot braucht eine, deshalb bildet Cardloader sie aus Sitzung und Karte, wenn das Feld leer ist. Bis zu 50 Buchstaben, Ziffern, - _ und . (nicht mit cl- beginnend), und keine zwei Karten mit derselben.",
      locked:
        "Ein Angebot behält seine Kennung, solange es auf eBay ist. Entferne das Angebot von eBay, um ihm eine andere zu geben.",
      last: "Zuletzt vorbereitet als {sku}",
    },
  },
  description: {
    insert: "Einfügen:",
    details:
      "Cardloaders eigene Beschreibung: der Titel, was über die Karte bekannt ist, und dass die Bilder die verkaufte Karte zeigen",
    hint: "Einfacher Text; eine leere Zeile beginnt einen neuen Absatz. Ein Teil in geschweiften Klammern wird aus jeder Karte ausgefüllt, und eine Zeile, deren Teile die Karte nicht hat, entfällt. {details} steht für Cardloaders eigene Beschreibung.",
    preview: "Vorschau",
    noPreview: "Keine Vorschau: {error}",
    tooLong:
      "eBay nimmt {limit} Zeichen an, und diese Beschreibung hat mit ihrer Formatierung {length}. Kürze sie, sonst wird das Angebot abgelehnt.",
  },
};
export default messages;
