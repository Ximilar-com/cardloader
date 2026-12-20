import type { Messages } from "..";
import type en from "../en/session";

const messages: Messages<typeof en> = {
  backToSessions: "Torna alle sessioni",
  grading: "Gradazione: {mode}",
  created: "Creata il {date}",
  pause: "Pausa",
  resume: "Riprendi",
  stop: "Ferma",
  run: "Avvia",
  scanMore: "Scansiona altre",
  runAgain: "Avvia di nuovo",
  retryFailed: "Riprova {count} non riuscite",
  upload: "Carica",
  uploadTitle: "Carica questa sessione su Ximilar Cards Cloud",
  publishOnEbay: "Pubblica su eBay",
  publishOnEbayTitle: "Pubblica le inserzioni preparate: vanno online su eBay, subito o quando scegli tu",
  sellMenu: "Metti in vendita o esporta le carte",
  sellExport: "Vendi / Esporta",
  sessionActions: "Azioni sessione",
  progress: {
    analysed: "<b>{done}</b> / {total} analizzate",
    inProgress: "{count} in corso",
    grading: "{count} in gradazione",
    failed: "{count} non riuscite",
    queued: "{count} in coda",
    left: "~{time} rimanenti",
    totalValue: "Valore totale {price}",
    apiCalls: { one: "{count} chiamata API", other: "{count} chiamate API" },
    apiCallsTitle: "Chiamate a pagamento all’API di Ximilar usate per queste carte",
    cropping: "{count} in ritaglio",
    pricing: "{count} in valutazione",
    waitingForAgent: "{count} in attesa dell’agente IA",
    tokens: { one: "{count} token", other: "{count} token" },
    tokensTitle:
      "Token elaborati dal servizio LLM per queste carte: {input} letti (domande e immagini), {output} scritti",
  },
  cloud: {
    notSynced: "Cards Cloud: non sincronizzata",
    synced: "Cards Cloud: {count} sincronizzate",
    waiting: "Cards Cloud: in attesa",
    open: "apri",
  },
  follow: "Segui",
  followTitle: "Tieni in vista la carta più recente",
  tryAgain: "Riprova",
  checkAgain: "Controlla di nuovo",
  bulk: {
    selected: "{count} selezionate",
    accept: "Accetta",
    acceptTitle: "Accetta le corrispondenze",
    unaccept: "Revoca",
    unacceptTitle: "Revoca le accettazioni",
    setLocation: "Imposta posizione…",
    turnUpright: "Raddrizza",
    turnUprightTitle: "Raddrizza le carte che Ximilar ha trovato capovolte, fronte e retro",
    analyseAgain: "Analizza di nuovo",
    analyseAgainTitle: "Analizza di nuovo queste carte (usa chiamate API)",
    waitUntilFinished: "Attendi che la sessione finisca",
    delete: "Elimina…",
    stopToDelete: "Ferma la sessione per eliminare carte",
    clear: "Annulla la selezione",
  },
  toast: {
    accepted: { one: "{count} corrispondenza accettata", other: "{count} corrispondenze accettate" },
    unaccepted: {
      one: "Accettazione revocata per {count} corrispondenza",
      other: "Accettazione revocata per {count} corrispondenze",
    },
    turned: "Raddrizzata",
    located: { one: "{count} carta ora in {location}", other: "{count} carte ora in {location}" },
  },
  filter: {
    all: "Tutte {count}",
    review: "Da rivedere {count}",
    failed: "Non riuscite {count}",
    corrected: "Corrette {count}",
    agent: "Dall’IA {count}",
    acceptAll: "Accetta tutte ({count})",
    acceptAllTitle: "Accetta ogni corrispondenza di questo elenco",
    confirmAll: "Conferma tutte ({count})",
    confirmAllTitle: "Hai controllato cosa ha fatto l’agente: le revisioni diventano tue",
    find: "Trova una carta…",
    findLabel: "Trova una carta",
  },
  empty: {
    nothingToReview: "Niente più da rivedere.",
    noMatch: "Nessuna carta corrisponde.",
    showAll: "Mostra tutte le carte",
    waiting: "In attesa della prima carta…",
    noCards: "Ancora nessuna carta — premi Avvia.",
  },
  position: "Carta {n} di {total}",
  publish: {
    title: "Pubblicare su eBay?",
    confirm: { one: "Pubblica {count} inserzione", other: "Pubblica {count} inserzioni" },
    text: {
      one: "L’inserzione va online su eBay al prezzo con cui è stata preparata. Le commissioni di eBay si applicano alla messa in vendita o alla vendita.",
      other:
        "{count} inserzioni vanno online su eBay ai prezzi con cui sono state preparate. Le commissioni di eBay si applicano alla messa in vendita o alla vendita.",
    },
    later: "Metti online più tardi",
    date: "Data",
    time: "Ora",
    laterHint:
      "eBay non mostra l’inserzione agli acquirenti fino ad allora e la avvia da solo. L’inizio può essere al massimo tra 3 settimane. Per cambiare l’inserzione prima, preparala di nuovo qui: eBay non permette di modificare sul suo sito un’inserzione creata da un’app.",
    schedule: { one: "Programma {count} inserzione", other: "Programma {count} inserzioni" },
    tooSoon: "Scegli un momento ad almeno 5 minuti da adesso.",
    tooLate: "eBay programma un’inserzione con al massimo 3 settimane di anticipo.",
    move: {
      title: {
        one: "Cambia quando va online",
        other: "Cambia quando vanno online",
      },
      text: {
        one: "L’inserzione va online su eBay al nuovo momento. Fino ad allora gli acquirenti non la vedono.",
        other: "{count} inserzioni vanno online su eBay al nuovo momento. Fino ad allora gli acquirenti non le vedono.",
      },
      confirm: "Cambia inizio",
    },
  },
  deleteCards: {
    title: { one: "Eliminare questa carta?", other: "Eliminare {count} carte?" },
    text: {
      one: "La carta viene rimossa da questa sessione con le sue miniature; le tue immagini restano dove sono e avviare di nuovo la sessione non la riporta indietro.",
      other:
        "Le carte vengono rimosse da questa sessione con le loro miniature; le tue immagini restano dove sono e avviare di nuovo la sessione non le riporta indietro.",
    },
    remote: "La copia su Cards Cloud le mantiene.",
  },
  location: {
    title: { one: "Posizione di {count} carta", other: "Posizione di {count} carte" },
    hint: "Dove sono conservate, ad es. “Scatola 4” o “Raccoglitore 2, pagina 7”. Si può cercare e finisce nell’esportazione CSV.",
    confirm: "Imposta posizione",
  },
  keys: {
    title: "Scorciatoie da tastiera",
    next: "Carta successiva",
    previous: "Carta precedente",
    accept: "Accetta la corrispondenza (di nuovo: revoca)",
    select: "Scegli quel candidato",
    edit: "Modifica la carta",
    delete: "Elimina la carta",
    close: "Chiudi la carta",
    shiftClick: "Maiusc + clic",
    range: "Seleziona un intervallo di carte",
    tip: "Suggerimento: il filtro “Da rivedere” elenca le carte che non hai ancora accettato. Premi A per accettarne una e passare alla successiva; ordina per Corrispondenza per vedere prima quelle incerte.",
  },
  ebay: {
    job: {
      drafts: "preparazione inserzioni",
      publish: "pubblicazione",
      refresh: "controllo inserzioni",
      remove: "rimozione",
      working: "in corso",
      update: "aggiornamento inserzioni",
    },
    running: "eBay: {job}…",
    runningProgress: "eBay: {job} {done}/{total}…",
    status: "eBay: {status}",
    drafts: { one: "{count} non pubblicata", other: "{count} non pubblicate" },
    scheduled: { one: "{count} programmata", other: "{count} programmate" },
    listed: "{count} in vendita",
    sold: "{count} vendute",
    nothingListed: "niente in vendita",
    stop: "Ferma",
    stopLabel: "Ferma l’attività eBay",
    check: "Controlla ora le inserzioni su eBay",
    checkLabel: "Controlla le inserzioni su eBay",
  },
  title: {
    rename: "Clicca per rinominare",
    name: "Nome della sessione",
  },
  csvExport: {
    title: "Esporta CSV",
    saveTo: "Salva in",
    pathPlaceholder: "Scegli dove va il file…",
    columns: "Colonne, in ordine ({count})",
    columnsHint:
      "Sposta una colonna con le frecce, escludila con ×, fai clic sul nome per darle un’altra intestazione nel file. La scelta resta per la prossima esportazione.",
    rename: "Rinomina {column} nel file",
    renameOk: "OK",
    repeated: "Due colonne hanno la stessa intestazione: {headers}.",
    reset: "Tutte, come sempre",
    none: "Nessuna",
    noColumns: "Aggiungi almeno una colonna.",
    leaveOut: "Escludi {column}",
    leftOut: "Escluse: fai clic su una per aggiungerla in fondo",
    add: "Aggiungi {column}",
    header: "L’intestazione del file",
    export: { one: "Esporta {count} carta", other: "Esporta {count} carte" },
  },
  actions: {
    exported: { one: "{count} carta esportata in {path}", other: "{count} carte esportate in {path}" },
    listOnEbay: "Metti in vendita su eBay…",
    listOnEbayTitle: "Crea inserzioni eBay per le carte identificate",
    waitUntilFinished: "Attendi che la sessione finisca",
    exportFor: "Esporta per {market}…",
    exportCsv: "Esporta CSV…",
    rename: "Rinomina…",
    settings: "Impostazioni…",
    stopToChangeSettings: "Ferma la sessione per cambiarne le impostazioni",
    duplicate: "Duplica…",
    showScans: "Mostra scansioni",
    showFolder: "Mostra cartella",
    compare: "Confronta con modello locale…",
    compareTitle: "Quanto spesso il modello sul dispositivo legge la stessa carta di Ximilar",
    delete: "Elimina…",
    renameTitle: "Rinomina sessione",
    renameHint: "Anche la copia su Cards Cloud viene rinominata.",
    renameConfirm: "Rinomina",
    showCrops: "Mostra le carte ritagliate",
  },
  deleteSessions: {
    titleOne: "Eliminare la sessione?",
    titleMany: "Eliminare {count} sessioni?",
    deleting: "Eliminazione…",
    textOne: {
      one: "“{name}” e la sua carta analizzata verranno rimosse da questo computer.",
      other: "“{name}” e le sue {count} carte analizzate verranno rimosse da questo computer.",
    },
    textMany: {
      one: "Queste sessioni e la loro unica carta analizzata verranno rimosse da questo computer:",
      other: "Queste sessioni e le loro {count} carte analizzate verranno rimosse da questo computer:",
    },
    thumbnails: "Con loro vengono eliminate anche miniature e immagini di gradazione.",
    scanned:
      "Anche le immagini scansionate da cardloader vengono eliminate; le cartelle di immagini che hai scelto non vengono mai toccate.",
    originals: "Le tue immagini originali non vengono mai toccate.",
    runningStopped: "Le sessioni in corso vengono prima fermate.",
    alsoRemoteOne: "Elimina anche la copia su Cards Cloud",
    alsoRemoteMany: "Elimina anche le copie su Cards Cloud ({count})",
    remoteDeleted: "La sessione remota, le sue carte e le immagini vengono eliminate per tutti nel workspace.",
    remoteKept: "Altrimenti la copia resta su Cards Cloud e si può ancora consultare lì.",
  },
  remote: {
    renameTitle: "Rinomina la sessione su Cards Cloud",
    deleteTitle: "Eliminare la sessione da Cards Cloud?",
    untitled: "Senza titolo",
    deleteText: {
      one: "“{name}” e la sua carta con le immagini vengono eliminate da Cards Cloud per tutti nel workspace. Una sessione locale da cui è stata caricata mantiene le sue carte; caricarla di nuovo crea lì una nuova sessione.",
      other:
        "“{name}” e le sue {count} carte con le immagini vengono eliminate da Cards Cloud per tutti nel workspace. Una sessione locale da cui è stata caricata mantiene le sue carte; caricarla di nuovo crea lì una nuova sessione.",
    },
  },
  addTo: {
    menu: "Aggiungi prezzi, gradazione o ritagli…",
    menuTitle:
      "Prezzi da eBay o dal tuo agente IA, un voto o la condizione, o immagini ritagliate, per carte già identificate, senza identificarle di nuovo",
    bulk: "Aggiungi prezzi, gradazione o ritagli…",
    title: "Aggiungi prezzi, gradazione o ritagli",
    introAll:
      "Ogni carta identificata di questa sessione riceve ciò che scegli. Le carte mantengono la loro identificazione e la tua revisione, e viene eseguito solo ciò che aggiungi. La sessione lo mantiene per le carte che riceverà in seguito.",
    intro: {
      one: "La carta selezionata riceve ciò che scegli. Mantiene la sua identificazione e la tua revisione, e viene eseguito solo ciò che aggiungi. La sessione lo mantiene per le carte che riceverà in seguito.",
      other:
        "Le {count} carte selezionate ricevono ciò che scegli. Mantengono la loro identificazione e la tua revisione, e viene eseguito solo ciò che aggiungi. La sessione lo mantiene per le carte che riceverà in seguito.",
    },
    ximilarNewOnly: "Solo sessioni nuove: i prezzi di Ximilar arrivano con la sua identificazione",
    run: "Aggiungi ed esegui",
    started: { one: "Aggiunta a {count} carta…", other: "Aggiunta a {count} carte…" },
    none: "Nessuna carta identificata a cui aggiungere: quelle in attesa, in corso o non identificate sono escluse.",
  },
  agentPrompt: {
    identify:
      "Identifica le carte della sessione Cardloader {name} (id {id}) tramite MCP, e continua finché nessuna carta ti aspetta.",
    price:
      "Dai un prezzo alle carte della sessione Cardloader {name} (id {id}) tramite MCP, e continua finché nessuna carta ti aspetta.",
    grade:
      "Grada le carte della sessione Cardloader {name} (id {id}) tramite MCP, e continua finché nessuna carta ti aspetta.",
    crop: "Ritaglia le carte della sessione Cardloader {name} (id {id}) tramite MCP, e continua finché nessuna carta ti aspetta.",
    identifyPrice:
      "Identifica le carte della sessione Cardloader {name} (id {id}) e dai loro un prezzo tramite MCP, e continua finché nessuna carta ti aspetta.",
    identifyGrade:
      "Identifica e grada le carte della sessione Cardloader {name} (id {id}) tramite MCP, e continua finché nessuna carta ti aspetta.",
    identifyCrop:
      "Identifica e ritaglia le carte della sessione Cardloader {name} (id {id}) tramite MCP, e continua finché nessuna carta ti aspetta.",
    priceGrade:
      "Dai un prezzo alle carte della sessione Cardloader {name} (id {id}) e gradale tramite MCP, e continua finché nessuna carta ti aspetta.",
    priceCrop:
      "Dai un prezzo alle carte della sessione Cardloader {name} (id {id}) e ritagliale tramite MCP, e continua finché nessuna carta ti aspetta.",
    gradeCrop:
      "Grada e ritaglia le carte della sessione Cardloader {name} (id {id}) tramite MCP, e continua finché nessuna carta ti aspetta.",
    identifyPriceGrade:
      "Identifica le carte della sessione Cardloader {name} (id {id}), dai loro un prezzo e gradale tramite MCP, e continua finché nessuna carta ti aspetta.",
    identifyPriceCrop:
      "Identifica le carte della sessione Cardloader {name} (id {id}), dai loro un prezzo e ritagliale tramite MCP, e continua finché nessuna carta ti aspetta.",
    identifyGradeCrop:
      "Identifica, grada e ritaglia le carte della sessione Cardloader {name} (id {id}) tramite MCP, e continua finché nessuna carta ti aspetta.",
    priceGradeCrop:
      "Dai un prezzo alle carte della sessione Cardloader {name} (id {id}), gradale e ritagliale tramite MCP, e continua finché nessuna carta ti aspetta.",
    identifyPriceGradeCrop:
      "Identifica le carte della sessione Cardloader {name} (id {id}), dai loro un prezzo, gradale e ritagliale tramite MCP, e continua finché nessuna carta ti aspetta.",
    withTitles: "{prompt} Scrivi anche il titolo dell’inserzione di ogni carta.",
    copy: "Copia il prompt",
  },
  agentGrading: {
    one: "<b>{count} carta</b> attende che il tuo agente IA la gradi. Chiedigli, ad es. in Claude: “{prompt}”",
    other: "<b>{count} carte</b> attendono che il tuo agente IA le gradi. Chiedigli, ad es. in Claude: “{prompt}”",
  },
  agentCropping: {
    one: "<b>{count} carta</b> attende che il tuo agente IA ne trovi gli angoli. Chiedigli, ad es. in Claude: “{prompt}”",
    other:
      "<b>{count} carte</b> attendono che il tuo agente IA ne trovi gli angoli. Chiedigli, ad es. in Claude: “{prompt}”",
  },
  agentPricing: {
    one: "<b>{count} carta</b> attende il prezzo del tuo agente IA. Chiedigli, ad es. in Claude: “{prompt}”",
    other: "<b>{count} carte</b> attendono i prezzi del tuo agente IA. Chiedigli, ad es. in Claude: “{prompt}”",
  },
  agentWaiting: {
    one: "<b>{count} carta</b> attende il tuo agente IA. Chiedigli, ad es. in Claude: “{prompt}”",
    other: "<b>{count} carte</b> attendono il tuo agente IA. Chiedigli, ad es. in Claude: “{prompt}”",
  },
};
export default messages;
