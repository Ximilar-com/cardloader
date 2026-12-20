import type { Messages } from "..";
import type en from "../en/session";

const messages: Messages<typeof en> = {
  backToSessions: "Zurück zu den Sitzungen",
  grading: "Grading: {mode}",
  created: "Erstellt {date}",
  pause: "Pausieren",
  resume: "Fortsetzen",
  stop: "Stoppen",
  run: "Starten",
  scanMore: "Mehr scannen",
  runAgain: "Erneut starten",
  retryFailed: "{count} fehlgeschlagene wiederholen",
  upload: "Hochladen",
  uploadTitle: "Diese Sitzung in Ximilar Cards Cloud hochladen",
  publishOnEbay: "Auf eBay veröffentlichen",
  publishOnEbayTitle:
    "Die vorbereiteten Angebote veröffentlichen: Sie gehen auf eBay live, sofort oder zu einem Zeitpunkt deiner Wahl",
  sellMenu: "Karten anbieten oder exportieren",
  sellExport: "Verkaufen / Export",
  sessionActions: "Sitzungsaktionen",
  progress: {
    analysed: "<b>{done}</b> / {total} analysiert",
    inProgress: "{count} in Arbeit",
    grading: "{count} im Grading",
    failed: "{count} fehlgeschlagen",
    queued: "{count} wartend",
    left: "noch ~{time}",
    totalValue: "Gesamtwert {price}",
    apiCalls: { one: "{count} API-Aufruf", other: "{count} API-Aufrufe" },
    apiCallsTitle: "Bezahlte Ximilar-API-Aufrufe für diese Karten",
    cropping: "{count} im Zuschnitt",
    pricing: "{count} in Preisermittlung",
    waitingForAgent: "{count} warten auf den KI-Agenten",
    tokens: { one: "{count} Token", other: "{count} Tokens" },
    tokensTitle:
      "Tokens, die der LLM-Dienst für diese Karten verarbeitet hat: {input} gelesen (Fragen und Bilder), {output} geschrieben",
  },
  cloud: {
    notSynced: "Cards Cloud: nicht synchronisiert",
    synced: "Cards Cloud: {count} synchronisiert",
    waiting: "Cards Cloud: wartet",
    open: "öffnen",
  },
  follow: "Folgen",
  followTitle: "Die neueste Karte im Blick behalten",
  tryAgain: "Erneut versuchen",
  checkAgain: "Erneut prüfen",
  bulk: {
    selected: "{count} ausgewählt",
    accept: "Übernehmen",
    acceptTitle: "Die Treffer übernehmen",
    unaccept: "Zurücknehmen",
    unacceptTitle: "Übernahme zurücknehmen",
    setLocation: "Lagerort festlegen…",
    turnUpright: "Aufrichten",
    turnUprightTitle: "Karten, die Ximilar auf dem Kopf fand, mit Vorder- und Rückseite drehen",
    analyseAgain: "Erneut analysieren",
    analyseAgainTitle: "Diese Karten erneut analysieren (kostet API-Aufrufe)",
    waitUntilFinished: "Warte, bis die Sitzung fertig ist",
    delete: "Löschen…",
    stopToDelete: "Stoppe die Sitzung, um Karten zu löschen",
    clear: "Auswahl aufheben",
  },
  toast: {
    accepted: { one: "{count} Treffer übernommen", other: "{count} Treffer übernommen" },
    unaccepted: { one: "{count} Übernahme zurückgenommen", other: "{count} Übernahmen zurückgenommen" },
    turned: "Aufgerichtet",
    located: { one: "{count} Karte jetzt in {location}", other: "{count} Karten jetzt in {location}" },
  },
  filter: {
    all: "Alle {count}",
    review: "Zu prüfen {count}",
    failed: "Fehlgeschlagen {count}",
    corrected: "Korrigiert {count}",
    agent: "Von KI {count}",
    acceptAll: "Alle {count} übernehmen",
    acceptAllTitle: "Jeden Treffer in dieser Liste übernehmen",
    confirmAll: "Alle {count} bestätigen",
    confirmAllTitle: "Du hast geprüft, was der Agent getan hat: Die Prüfungen werden deine",
    find: "Karte finden…",
    findLabel: "Karte finden",
  },
  empty: {
    nothingToReview: "Nichts mehr zu prüfen.",
    noMatch: "Keine passenden Karten.",
    showAll: "Alle Karten zeigen",
    waiting: "Warte auf die erste Karte…",
    noCards: "Noch keine Karten — klicke auf Starten.",
  },
  position: "Karte {n} von {total}",
  publish: {
    title: "Auf eBay veröffentlichen?",
    confirm: { one: "{count} Angebot veröffentlichen", other: "{count} Angebote veröffentlichen" },
    text: {
      one: "Das Angebot geht auf eBay live, zu dem Preis, mit dem es vorbereitet wurde. Sobald gelistet oder verkauft, fallen eBay-Gebühren an.",
      other:
        "{count} Angebote gehen auf eBay live, zu den Preisen, mit denen sie vorbereitet wurden. Sobald gelistet oder verkauft, fallen eBay-Gebühren an.",
    },
    later: "Später live gehen",
    date: "Datum",
    time: "Uhrzeit",
    laterHint:
      "eBay zeigt das Angebot Käufern bis dahin nicht und startet es von selbst. Der Start darf höchstens 3 Wochen in der Zukunft liegen. Um das Angebot vorher zu ändern, bereite es hier erneut vor: Ein über eine App erstelltes Angebot lässt sich auf der eBay-Website nicht bearbeiten.",
    schedule: { one: "{count} Angebot planen", other: "{count} Angebote planen" },
    tooSoon: "Wähle einen Zeitpunkt, der mindestens 5 Minuten entfernt ist.",
    tooLate: "eBay plant ein Angebot höchstens 3 Wochen im Voraus.",
    move: {
      title: {
        one: "Start ändern",
        other: "Start ändern",
      },
      text: {
        one: "Das Angebot geht zum neuen Zeitpunkt auf eBay live. Bis dahin sehen Käufer es nicht.",
        other: "{count} Angebote gehen zum neuen Zeitpunkt auf eBay live. Bis dahin sehen Käufer sie nicht.",
      },
      confirm: "Start ändern",
    },
  },
  deleteCards: {
    title: { one: "Diese Karte löschen?", other: "{count} Karten löschen?" },
    text: {
      one: "Die Karte wird mit ihrem Vorschaubild aus dieser Sitzung entfernt; deine Bilder bleiben, wo sie sind, und ein erneuter Lauf der Sitzung holt sie nicht zurück.",
      other:
        "Die Karten werden mit ihren Vorschaubildern aus dieser Sitzung entfernt; deine Bilder bleiben, wo sie sind, und ein erneuter Lauf der Sitzung holt sie nicht zurück.",
    },
    remote: "Die Kopie in Cards Cloud behält sie.",
  },
  location: {
    title: { one: "Lagerort von {count} Karte", other: "Lagerort von {count} Karten" },
    hint: "Wo sie liegen, z. B. „Box 4“ oder „Ordner 2, Seite 7“. Danach kann man suchen, und er kommt in den CSV-Export.",
    confirm: "Lagerort festlegen",
  },
  keys: {
    title: "Tastenkürzel",
    next: "Nächste Karte",
    previous: "Vorherige Karte",
    accept: "Treffer übernehmen (nochmals: zurücknehmen)",
    select: "Diesen Kandidaten wählen",
    edit: "Karte bearbeiten",
    delete: "Karte löschen",
    close: "Karte schließen",
    shiftClick: "Umschalt + Klick",
    range: "Einen Bereich von Karten auswählen",
    tip: "Tipp: Der Filter „Zu prüfen“ zeigt die Karten, die du noch nicht übernommen hast. Drücke A, um eine zu übernehmen und zur nächsten zu gehen; sortiere nach Treffer, um die unsicheren zuerst zu sehen.",
  },
  ebay: {
    job: {
      drafts: "Angebote werden vorbereitet",
      publish: "wird veröffentlicht",
      refresh: "Angebote werden geprüft",
      remove: "wird entfernt",
      working: "in Arbeit",
      update: "Angebote werden aktualisiert",
    },
    running: "eBay: {job}…",
    runningProgress: "eBay: {job} {done}/{total}…",
    status: "eBay: {status}",
    drafts: { one: "{count} unveröffentlicht", other: "{count} unveröffentlicht" },
    scheduled: { one: "{count} geplant", other: "{count} geplant" },
    listed: "{count} gelistet",
    sold: "{count} verkauft",
    nothingListed: "nichts gelistet",
    stop: "Stoppen",
    stopLabel: "eBay-Auftrag stoppen",
    check: "Die Angebote auf eBay jetzt prüfen",
    checkLabel: "Die Angebote auf eBay prüfen",
  },
  title: {
    rename: "Zum Umbenennen klicken",
    name: "Sitzungsname",
  },
  csvExport: {
    title: "CSV exportieren",
    saveTo: "Speichern unter",
    pathPlaceholder: "Wähle, wohin die Datei kommt…",
    columns: "Spalten, in Reihenfolge ({count})",
    columnsHint:
      "Verschiebe eine Spalte mit den Pfeilen, lass sie mit × weg, klicke ihren Namen an, um ihr in der Datei eine andere Überschrift zu geben. Die Auswahl bleibt für den nächsten Export.",
    rename: "{column} in der Datei umbenennen",
    renameOk: "OK",
    repeated: "Zwei Spalten haben dieselbe Überschrift: {headers}.",
    reset: "Alle, wie gewohnt",
    none: "Keine",
    noColumns: "Füge mindestens eine Spalte hinzu.",
    leaveOut: "{column} weglassen",
    leftOut: "Weggelassen: klicke eine an, um sie am Ende anzufügen",
    add: "{column} hinzufügen",
    header: "Die Kopfzeile der Datei",
    export: { one: "{count} Karte exportieren", other: "{count} Karten exportieren" },
  },
  actions: {
    exported: {
      one: "{count} Karte nach {path} exportiert",
      other: "{count} Karten nach {path} exportiert",
    },
    listOnEbay: "Auf eBay anbieten…",
    listOnEbayTitle: "eBay-Angebote für die erkannten Karten erstellen",
    waitUntilFinished: "Warte, bis die Sitzung fertig ist",
    exportFor: "Export für {market}…",
    exportCsv: "CSV exportieren…",
    rename: "Umbenennen…",
    settings: "Einstellungen…",
    stopToChangeSettings: "Stoppe die Sitzung, um ihre Einstellungen zu ändern",
    duplicate: "Duplizieren…",
    showScans: "Scans zeigen",
    showFolder: "Ordner zeigen",
    compare: "Mit lokalem Modell vergleichen…",
    compareTitle: "Wie oft das Modell auf dem Gerät dieselbe Karte liest wie Ximilar",
    delete: "Löschen…",
    renameTitle: "Sitzung umbenennen",
    renameHint: "Die Kopie in Cards Cloud wird auch umbenannt.",
    renameConfirm: "Umbenennen",
    showCrops: "Zugeschnittene Karten zeigen",
  },
  deleteSessions: {
    titleOne: "Sitzung löschen?",
    titleMany: "{count} Sitzungen löschen?",
    deleting: "Wird gelöscht…",
    textOne: {
      one: "„{name}“ und die {count} analysierte Karte werden von diesem Computer entfernt.",
      other: "„{name}“ und die {count} analysierten Karten werden von diesem Computer entfernt.",
    },
    textMany: {
      one: "Diese Sitzungen und ihre {count} analysierte Karte werden von diesem Computer entfernt:",
      other: "Diese Sitzungen und ihre {count} analysierten Karten werden von diesem Computer entfernt:",
    },
    thumbnails: "Vorschaubilder und Grading-Bilder werden mitgelöscht.",
    scanned:
      "Von Cardloader gescannte Bilder werden ebenfalls gelöscht; von dir gewählte Bilderordner bleiben immer unberührt.",
    originals: "Deine Originalbilder bleiben immer unberührt.",
    runningStopped: "Laufende Sitzungen werden zuerst gestoppt.",
    alsoRemoteOne: "Auch die Kopie in Cards Cloud löschen",
    alsoRemoteMany: "Auch die Kopien in Cards Cloud löschen ({count})",
    remoteDeleted: "Die Remote-Sitzung, ihre Karten und Bilder werden für alle im Workspace gelöscht.",
    remoteKept: "Sonst bleibt die Kopie in Cards Cloud und kann dort weiter angesehen werden.",
  },
  remote: {
    renameTitle: "Sitzung in Cards Cloud umbenennen",
    deleteTitle: "Sitzung aus Cards Cloud löschen?",
    untitled: "Ohne Titel",
    deleteText: {
      one: "„{name}“ und ihre {count} Karte samt Bildern werden für alle im Workspace aus Cards Cloud gelöscht. Eine lokale Sitzung, aus der sie hochgeladen wurde, behält ihre Karten; ein erneuter Upload legt dort eine neue Sitzung an.",
      other:
        "„{name}“ und ihre {count} Karten samt Bildern werden für alle im Workspace aus Cards Cloud gelöscht. Eine lokale Sitzung, aus der sie hochgeladen wurde, behält ihre Karten; ein erneuter Upload legt dort eine neue Sitzung an.",
    },
  },
  addTo: {
    menu: "Preise, Bewertung oder Zuschnitte hinzufügen…",
    menuTitle:
      "Preise von eBay oder deinem KI-Agenten, eine Note oder den Zustand, oder zugeschnittene Bilder für bereits erkannte Karten – ohne sie erneut zu erkennen",
    bulk: "Preise, Bewertung oder Zuschnitte hinzufügen…",
    title: "Preise, Bewertung oder Zuschnitte hinzufügen",
    introAll:
      "Jede erkannte Karte dieser Sitzung bekommt, was du wählst. Die Karten behalten ihre Erkennung und deine Prüfung, und nur das Hinzugefügte wird ausgeführt. Die Sitzung behält es für später hinzukommende Karten.",
    intro: {
      one: "Die ausgewählte Karte bekommt, was du wählst. Sie behält ihre Erkennung und deine Prüfung, und nur das Hinzugefügte wird ausgeführt. Die Sitzung behält es für später hinzukommende Karten.",
      other:
        "Die {count} ausgewählten Karten bekommen, was du wählst. Sie behalten ihre Erkennung und deine Prüfung, und nur das Hinzugefügte wird ausgeführt. Die Sitzung behält es für später hinzukommende Karten.",
    },
    ximilarNewOnly: "Nur für neue Sitzungen: Ximilars Preise kommen mit seiner Erkennung",
    run: "Hinzufügen und ausführen",
    started: { one: "Wird zu {count} Karte hinzugefügt…", other: "Wird zu {count} Karten hinzugefügt…" },
    none: "Keine erkannte Karte zum Ergänzen: wartende, laufende oder nicht erkannte Karten werden ausgelassen.",
  },
  agentPrompt: {
    identify:
      "Erkenne die Karten der Cardloader-Sitzung {name} (id {id}) über MCP, bis keine Karte mehr auf dich wartet.",
    price:
      "Bepreise die Karten der Cardloader-Sitzung {name} (id {id}) über MCP, bis keine Karte mehr auf dich wartet.",
    grade: "Grade die Karten der Cardloader-Sitzung {name} (id {id}) über MCP, bis keine Karte mehr auf dich wartet.",
    crop: "Schneide die Karten der Cardloader-Sitzung {name} (id {id}) über MCP zu, bis keine Karte mehr auf dich wartet.",
    identifyPrice:
      "Erkenne und bepreise die Karten der Cardloader-Sitzung {name} (id {id}) über MCP, bis keine Karte mehr auf dich wartet.",
    identifyGrade:
      "Erkenne und grade die Karten der Cardloader-Sitzung {name} (id {id}) über MCP, bis keine Karte mehr auf dich wartet.",
    identifyCrop:
      "Erkenne die Karten der Cardloader-Sitzung {name} (id {id}) über MCP und schneide sie zu, bis keine Karte mehr auf dich wartet.",
    priceGrade:
      "Bepreise und grade die Karten der Cardloader-Sitzung {name} (id {id}) über MCP, bis keine Karte mehr auf dich wartet.",
    priceCrop:
      "Bepreise die Karten der Cardloader-Sitzung {name} (id {id}) über MCP und schneide sie zu, bis keine Karte mehr auf dich wartet.",
    gradeCrop:
      "Grade die Karten der Cardloader-Sitzung {name} (id {id}) über MCP und schneide sie zu, bis keine Karte mehr auf dich wartet.",
    identifyPriceGrade:
      "Erkenne, bepreise und grade die Karten der Cardloader-Sitzung {name} (id {id}) über MCP, bis keine Karte mehr auf dich wartet.",
    identifyPriceCrop:
      "Erkenne und bepreise die Karten der Cardloader-Sitzung {name} (id {id}) über MCP und schneide sie zu, bis keine Karte mehr auf dich wartet.",
    identifyGradeCrop:
      "Erkenne und grade die Karten der Cardloader-Sitzung {name} (id {id}) über MCP und schneide sie zu, bis keine Karte mehr auf dich wartet.",
    priceGradeCrop:
      "Bepreise und grade die Karten der Cardloader-Sitzung {name} (id {id}) über MCP und schneide sie zu, bis keine Karte mehr auf dich wartet.",
    identifyPriceGradeCrop:
      "Erkenne, bepreise und grade die Karten der Cardloader-Sitzung {name} (id {id}) über MCP und schneide sie zu, bis keine Karte mehr auf dich wartet.",
    withTitles: "{prompt} Schreibe auch den Angebotstitel jeder Karte.",
    copy: "Prompt kopieren",
  },
  agentGrading: {
    one: "<b>{count} Karte</b> wartet darauf, dass dein KI-Agent sie gradet. Bitte ihn, z. B. in Claude: „{prompt}“",
    other: "<b>{count} Karten</b> warten darauf, dass dein KI-Agent sie gradet. Bitte ihn, z. B. in Claude: „{prompt}“",
  },
  agentCropping: {
    one: "<b>{count} Karte</b> wartet darauf, dass dein KI-Agent ihre Ecken findet. Bitte ihn, z. B. in Claude: „{prompt}“",
    other:
      "<b>{count} Karten</b> warten darauf, dass dein KI-Agent ihre Ecken findet. Bitte ihn, z. B. in Claude: „{prompt}“",
  },
  agentPricing: {
    one: "<b>{count} Karte</b> wartet auf den Preis deines KI-Agenten. Bitte ihn, z. B. in Claude: „{prompt}“",
    other: "<b>{count} Karten</b> warten auf die Preise deines KI-Agenten. Bitte ihn, z. B. in Claude: „{prompt}“",
  },
  agentWaiting: {
    one: "<b>{count} Karte</b> wartet auf deinen KI-Agenten. Bitte ihn, z. B. in Claude: „{prompt}“",
    other: "<b>{count} Karten</b> warten auf deinen KI-Agenten. Bitte ihn, z. B. in Claude: „{prompt}“",
  },
};
export default messages;
