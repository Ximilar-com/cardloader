import type { Messages } from "..";
import type en from "../en/chat";

const messages: Messages<typeof en> = {
  start: {
    heading: "Frag nach deinen Karten oder lass etwas erledigen",
    text: "Der Assistent liest deine Sitzungen, Karten, Preise, Angebote und Boxen. Er kann auch Sitzungen ausführen, Karten prüfen und Angebote für dich vorbereiten.",
    examples: {
      analyse: "Analysiere den Ordner …",
      valuable: "Welche Karte meiner letzten Sitzung ist am meisten wert?",
      listings: "Wie viele meiner Angebote sind bei eBay online?",
      boxes: "Wie viele Karten sind in jeder Box?",
    },
  },
  input: {
    first: "Frag etwas zu deinen Karten…",
    next: "Nachricht schreiben…",
    send: "Senden",
    stop: "Stopp",
    keys: "Enter sendet · Umschalt + Enter beginnt eine neue Zeile",
  },
  model: {
    service: "Dienst",
    model: "Modell",
    noKey: "Es gibt noch keinen API-Schlüssel für {service}. <link>In den Einstellungen hinzufügen</link>",
    sends:
      "{service} erhält deine Nachrichten und was der Assistent dafür nachschlägt: Namen von Karten und Sitzungen, Preise, Notizen, Ordnerpfade, Angebote und, wenn er sich eine Karte ansieht, ihre Bilder. Abgerechnet wird pro Token über deinen Schlüssel.",
  },
  mode: {
    label: "Änderungen",
    ask: "Vor jeder Änderung fragen",
    askHint: "Lesen läuft sofort. Was etwas ändert, wartet auf dein Ja.",
    run: "Ausführen und prüfen ohne Nachfrage",
    runHint:
      "Sitzungen, Prüfungen und Bearbeitungen laufen sofort. Marktplätze, Löschen und Einstellungen fragen weiterhin.",
  },
  list: {
    empty: "Noch keine Unterhaltungen. Sie werden hier aufgelistet.",
    name: "Unterhaltung",
    model: "Modell",
    messages: "Nachrichten",
    tokens: "Tokens",
    updated: "Letzte Nachricht",
    answering: "Antwortet…",
    asks: "Wartet auf dich",
    actions: "Aktionen für {name}",
    deleteTitle: "„{name}“ löschen?",
    deleteText:
      "Die Unterhaltung wird von diesem Computer gelöscht. Was der Assistent geändert hat, bleibt, wie es ist.",
    deleted: "Unterhaltung gelöscht",
  },
  back: "Alle Unterhaltungen",
  newChat: "Neuer Chat",
  gone: "Diese Unterhaltung gibt es nicht mehr.",
  thinking: "Denkt nach…",
  step: {
    running: "Läuft…",
    waiting: "Als Nächstes",
    failed: "Fehlgeschlagen",
    declined: "Abgelehnt",
    notRun: "Nicht ausgeführt",
    answered: "Antwort",
    pictures: {
      one: "{count} Bild",
      other: "{count} Bilder",
    },
  },
  ask: {
    title: "Der Assistent möchte:",
    allow: "Erlauben",
    decline: "Ablehnen",
    run: "Das führt Sitzungen aus oder ändert Sitzungen und Karten.",
    market: "Das ändert Angebote bei eBay oder schreibt Marktplatz-Dateien. Veröffentlichen kann Gebühren kosten.",
    delete: "Das löscht aus Cardloader und lässt sich nicht rückgängig machen.",
    settings: "Das ändert die Standardwerte neuer Sitzungen.",
  },
  note: {
    stopped: "Angehalten.",
    steps: "Der Assistent hat nach vielen Schritten angehalten. Schreib „weiter“, damit er fortfährt.",
    empty: "Das Modell hat nicht geantwortet. Frag noch einmal.",
    error: "Keine Antwort: {error}",
  },
};
export default messages;
