import type { Messages } from "..";
import type en from "../en/cards";

const messages: Messages<typeof en> = {
  title: "Karten",
  total: { one: "<b>{count}</b> Karte", other: "<b>{count}</b> Karten" },
  intro:
    "Alle erkannten Karten deiner Sitzungen auf diesem Computer. Suche nach Name, Set, Nummer, Lagerort oder Notizen.",
  filter: {
    all: "Alle",
    review: "Zu prüfen",
    graded: "Bewertet",
    duplicates: "Duplikate",
    agent: "Von KI",
  },
  selected: "{count} ausgewählt",
  accept: "Übernehmen",
  accepted: { one: "{count} Treffer übernommen", other: "{count} Treffer übernommen" },
  unaccept: "Zurücknehmen",
  unacceptTitle: "Übernahme zurücknehmen",
  unaccepted: { one: "{count} Übernahme zurückgenommen", other: "{count} Übernahmen zurückgenommen" },
  setLocation: "Lagerort festlegen…",
  turnUpright: "Aufrichten",
  turnUprightTitle: "Karten, die Ximilar auf dem Kopf fand, mit Vorder- und Rückseite drehen",
  clearSelection: "Auswahl aufheben",
  searchPlaceholder: "Name, Set, Nummer, Lagerort…",
  search: "Karten suchen",
  showingNewest: "Die neuesten {count} werden gezeigt — suche oder filtere, um die anderen zu finden.",
  noMatch: "Keine passenden Karten.",
  empty: "Noch keine erkannten Karten.",
  goToSessions: "Zu den Sitzungen",
  position: "Karte {at} von {count}",
  turned: "Aufgerichtet",
  inSession: "In Sitzung „{name}“",
  location: {
    title: { one: "Lagerort von {count} Karte", other: "Lagerort von {count} Karten" },
    hint: "Wo sie liegen, z. B. „Box 4“ oder „Ordner 2, Seite 7“. Danach kann man suchen, und er kommt in den CSV-Export.",
    confirm: "Lagerort festlegen",
    done: { one: "{count} Karte jetzt in {location}", other: "{count} Karten jetzt in {location}" },
  },
  ebay: {
    menu: "eBay-Angebote der angehakten Karten vorbereiten, veröffentlichen oder entfernen",
    prepare: "Angebote vorbereiten… ({count})",
    publish: "Veröffentlichen… ({count})",
    nothingToPublish: "Keine der angehakten Karten hat ein unveröffentlichtes Angebot",
    reschedule: "Start ändern… ({count})",
    remove: "Von eBay entfernen… ({count})",
    removeTitle: {
      one: "Dieses Angebot von eBay entfernen?",
      other: "{count} Angebote von eBay entfernen?",
    },
    removeText:
      "Unveröffentlichte Angebote werden gelöscht; geplante und laufende enden. Die Karten bleiben in Cardloader.",
    removeConfirm: "Entfernen",
  },
  market: {
    title: "Marktplätze",
    intro:
      "Jede Karte als ihr eBay-Angebot. Klicke auf einen Titel, einen Preis oder Name, Set, Nummer oder Jahr einer Karte, um sie zu ändern; hake Karten an, um ihre Angebote vorzubereiten, zu aktualisieren, zu veröffentlichen oder zu entfernen, egal aus welchen Sitzungen sie stammen.",
    options: "Angebotsoptionen…",
    update: "Auf eBay aktualisieren ({count})",
    updateTitle: "Sendet eBay die angehakten Angebote, die hier seitdem geändert wurden",
  },
};
export default messages;
