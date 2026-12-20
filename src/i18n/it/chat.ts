import type { Messages } from "..";
import type en from "../en/chat";

const messages: Messages<typeof en> = {
  start: {
    heading: "Chiedi delle tue carte, o fai fare qualcosa",
    text: "L’assistente legge le tue sessioni, carte, prezzi, inserzioni e scatole. Può anche avviare sessioni, controllare le carte e preparare inserzioni per te.",
    examples: {
      analyse: "Analizza la cartella …",
      valuable: "Quale carta della mia ultima sessione vale di più?",
      listings: "Quante delle mie inserzioni sono online su eBay?",
      boxes: "Quante carte ci sono in ogni scatola?",
    },
  },
  input: {
    first: "Chiedi qualsiasi cosa sulle tue carte…",
    next: "Scrivi un messaggio…",
    send: "Invia",
    stop: "Ferma",
    keys: "Invio manda · Maiusc + Invio va a capo",
  },
  model: {
    service: "Servizio",
    model: "Modello",
    noKey: "Non c’è ancora una chiave API di {service}. <link>Aggiungila nelle Impostazioni</link>",
    sends:
      "{service} riceve i tuoi messaggi e ciò che l’assistente consulta per rispondere: nomi di carte e sessioni, prezzi, note, percorsi delle cartelle, inserzioni e, quando guarda una carta, le sue immagini. Fattura a token sulla tua chiave.",
  },
  mode: {
    label: "Modifiche",
    ask: "Chiedi prima di ogni modifica",
    askHint: "La lettura parte subito. Ciò che modifica qualcosa aspetta il tuo sì.",
    run: "Avvia e controlla senza chiedere",
    runHint:
      "Sessioni, controlli e modifiche partono subito. Marketplace, eliminazioni e impostazioni chiedono comunque.",
  },
  list: {
    empty: "Ancora nessuna conversazione. Compariranno qui.",
    name: "Conversazione",
    model: "Modello",
    messages: "Messaggi",
    tokens: "Token",
    updated: "Ultimo messaggio",
    answering: "Sta rispondendo…",
    asks: "Ti aspetta",
    actions: "Azioni per {name}",
    deleteTitle: "Eliminare “{name}”?",
    deleteText: "La conversazione viene eliminata da questo computer. Ciò che l’assistente ha modificato resta com’è.",
    deleted: "Conversazione eliminata",
  },
  back: "Tutte le conversazioni",
  newChat: "Nuova chat",
  gone: "Questa conversazione non c’è più.",
  thinking: "Sta pensando…",
  step: {
    running: "In corso…",
    waiting: "In attesa",
    failed: "Non riuscito",
    declined: "Rifiutato",
    notRun: "Non eseguito",
    answered: "Risposta",
    pictures: {
      one: "{count} immagine",
      other: "{count} immagini",
    },
  },
  ask: {
    title: "L’assistente vuole:",
    allow: "Consenti",
    decline: "Rifiuta",
    run: "Avvia o modifica sessioni e carte.",
    market: "Modifica inserzioni su eBay o scrive file per i marketplace. Pubblicare può costare commissioni.",
    delete: "Elimina da Cardloader e non si può annullare.",
    settings: "Modifica i valori predefiniti delle nuove sessioni.",
  },
  note: {
    stopped: "Fermato.",
    steps: "L’assistente si è fermato dopo molti passaggi. Scrivi “continua” per farlo proseguire.",
    empty: "Il modello non ha risposto. Chiedi di nuovo.",
    error: "Nessuna risposta: {error}",
  },
};
export default messages;
