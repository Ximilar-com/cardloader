import type { Messages } from "..";
import type en from "../en/newSession";

const messages: Messages<typeof en> = {
  title: {
    new: "Nuova sessione",
    edit: "Impostazioni sessione",
    duplicate: "Duplica sessione",
  },
  copyName: "{name} (copia)",
  importing: "Importazione…",
  import: "Importa",
  create: "Crea",
  importAndRun: "Importa e avvia",
  importAndRunTitle: "Importa, poi analizza le immagini e carica come impostato qui sotto",
  createAndRun: "Crea e avvia",
  needsToken: "Imposta il token API di Ximilar in Impostazioni prima di avviare una sessione.",
  needsModel: "Scarica un modello locale in Impostazioni prima di avviare questa sessione.",
  needsLlmKey: "Aggiungi la tua chiave API di {service} in Impostazioni prima di avviare questa sessione.",
  editNote:
    "Le modifiche valgono per le carte analizzate da ora in poi. Le carte già analizzate mantengono i loro risultati; usa <b>Duplica</b> per analizzare di nuovo la stessa origine con altre impostazioni.",
  name: "Nome",
  source: "Origine",
  sources: {
    folder: "Analizza le immagini di una cartella",
    watch_folder: "Analizza le immagini mentre un’altra app le salva",
    scanner: "Scansiona una pila di carte (ad es. fi-8170)",
    csv: "Importa carte o percorsi di immagini da un foglio di calcolo",
  },
  browse: "Sfoglia",
  csv: {
    label: "File CSV",
    help: "Una carta per riga. Le righe con un nome di carta (e set, numero, prezzo, voto…) vengono importate come carte identificate; le righe con solo un percorso di immagine vengono analizzate. Un’esportazione CSV di cardloader si reimporta così com’era.",
    reanalyze: "Analizza di nuovo le immagini delle {count} righe identificate",
    summary: "<b>{rows}</b>: {cards} da importare, {images} da analizzare.",
    summarySkipped: "<b>{rows}</b>: {cards} da importare, {images} da analizzare, {skipped} vuote saltate.",
    rows: { one: "{count} riga", other: "{count} righe" },
    identifiedCards: { one: "{count} carta identificata", other: "{count} carte identificate" },
    images: { one: "{count} immagine", other: "{count} immagini" },
    missingImages: {
      one: "{count} riga rimanda a immagini mancanti.",
      other: "{count} righe rimandano a immagini mancanti.",
    },
    columns: "Colonne: {columns}",
  },
  folder: {
    label: "Cartella",
    chooseWatch: "Scegli la cartella in cui la tua app di scansione salva le immagini.",
    choose: "Scegli la cartella con le immagini delle tue carte.",
    noImages: "Nessuna immagine in questa cartella (JPEG, PNG, WebP, TIFF o BMP).",
    found: { one: "{count} immagine trovata", other: "{count} immagini trovate" },
    foundWatching: {
      one: "{count} immagine trovata — le nuove immagini vengono prese mentre la sessione è in corso",
      other: "{count} immagini trovate — le nuove immagini vengono prese mentre la sessione è in corso",
    },
  },
  cost: {
    local: "identificate su questo computer, nessuna chiamata API",
    calls: { one: "circa {count} chiamata API", other: "circa {count} chiamate API" },
    callsCloud: {
      one: "circa {count} chiamata API per Cards Cloud",
      other: "circa {count} chiamate API per Cards Cloud",
    },
    callsMagicAi: {
      one: "circa {count} chiamata API (Magic AI può aggiungerne altre)",
      other: "circa {count} chiamate API (Magic AI può aggiungerne altre)",
    },
    localGrade: "gradate su questo computer, nessuna chiamata API",
    agentGrade: "gradate dal tuo agente IA, nessuna chiamata API",
    none: "nessuna chiamata API",
    agent: "identificate dal tuo agente IA, nessuna chiamata API",
    llm: "nessuna chiamata API Ximilar; {service} addebita i token",
    callsLlm: {
      one: "circa {count} chiamata API Ximilar, più i token di {service}",
      other: "circa {count} chiamate API Ximilar, più i token di {service}",
    },
  },
  scanner: {
    label: "Scanner",
    searching: "Ricerca…",
    noneFound: "Nessuno scanner trovato",
    resolution: "Risoluzione",
    dpiWhenNotGrading: "300 dpi senza gradazione.",
    sides: "Lati",
    duplex: "Fronte + retro",
    frontOnly: "Solo fronte",
    multifeed: "Rilevamento alimentazione multipla",
    shared: "Queste sono le tue impostazioni Scanner: cambiarle qui le cambia per ogni sessione con scanner.",
  },
  identifyWith: "Identifica con",
  model: "Modello",
  noModel: "Nessun modello scaricato",
  notDownloaded: "non scaricato",
  localNote:
    "Gira su questo computer: legge nome, numero di collezione e anno stampati su ogni carta e stima voti e condizione. Niente prezzi né altri candidati.",
  localBack: {
    label: "Usa fronte e retro per l’identificazione",
    hint: "Abbina fronte e retro di ogni carta e li mostra entrambi al modello: le carte sportive riportano numero, anno e serie sul retro. Attivo di default per le carte sportive. Circa il doppio del tempo per carta.",
  },
  writeTitles: {
    label: "Genera titoli ottimizzati per le inserzioni (al massimo 80 caratteri)",
    agentHint:
      "Il tuo agente IA scrive anche il titolo dell’inserzione di ogni carta, con ciò che cercano gli acquirenti: la parallela e il suo colore, l’autografo, il numero di serie, RC. Viene salvato con la carta, e lo usano eBay, Whatnot, Shopify e l’esportazione CSV.",
    localHint:
      "Il modello guarda ogni carta ancora una volta e scrive il titolo della sua inserzione, con la parallela, l’autografo, il numero di serie o RC se li vede. Viene salvato con la carta, e lo usano eBay, Whatnot, Shopify e l’esportazione CSV. Circa il doppio del tempo per carta.",
    needsModel:
      "I piccoli modelli LFM non possono: inventano numeri di serie e voti. Scegli sopra un modello Qwen3.5 o Gemma 4.",
    templateMakes:
      "Il modello di titolo scelto sotto forma i titoli esattamente, da ciò che legge il tuo agente. Scegli Predefinito perché li scriva l’agente.",
    llmHint:
      "{service} scrive anche il titolo dell’inserzione di ogni carta, con ciò che cercano gli acquirenti: la parallela e il suo colore, l’autografo, il numero di serie, RC. Viene salvato con la carta, e lo usano eBay, Whatnot, Shopify e l’esportazione CSV.",
    llmTemplateMakes:
      "Il modello di titolo scelto sotto forma i titoli esattamente, da ciò che legge {service}. Scegli Predefinito perché li scriva {service}.",
  },
  titleTemplate: {
    label: "Modello di titolo",
    default: "Predefinito",
    defaultHint: "il primo adatto a ogni carta",
    usual: "Titolo abituale",
    usualHint: "nessun modello",
    agentNote: "Il tuo agente mantiene quest’ordine e le tue parole, e aggiunge ciò che manca.",
    localNote: "Il modello locale scrive i titoli da sé. Il modello di titolo forma quelli che non riesce a scrivere.",
    exactNote: "Il modello di titolo è seguito esattamente, con i dettagli che il modello locale vede sulla carta.",
    llmNote: "{service} mantiene questo ordine e le tue parole, e aggiunge ciò che manca.",
  },
  identifyAs: "Identifica come",
  grading: "Gradazione",
  imagesPerCard: "Immagini per carta",
  pairingWarning: {
    single: {
      title: "Ogni immagine diventa una carta.",
      text: "Se le immagini comprendono anche i retri, ogni retro viene analizzato come un’altra carta, con le sue chiamate API e il suo prezzo. In quel caso scegli «Coppie fronte + retro».",
    },
    frontBack: {
      title: "Ogni due immagini formano una carta.",
      text: "Fronti e retri sono abbinati per nome (card_front / card_back, card_F / card_B), altrimenti a due a due in ordine: fronte, retro, fronte, retro. Con soli fronti, una carta su due verrebbe presa per il retro della precedente e lasciata fuori.",
    },
    odd: "Questa cartella ha un numero dispari di immagini ({count}): una carta resterebbe senza retro, oppure le coppie sono sfasate. Controlla che non manchi un lato.",
  },
  conditionScale: "Scala delle condizioni",
  priceStats: "Statistiche prezzi",
  readSlabs: "Leggi le etichette degli slab gradati",
  syncRemote: "Sincronizza con Ximilar Cards Cloud",
  known: {
    title: "Più veloce e più preciso",
    intro:
      "Di’ a Ximilar cosa sai già delle carte, così non deve ricavarlo. Spunta solo ciò che vale per ogni immagine: un valore sbagliato peggiora le corrispondenze.",
    skipDetection: "Salta il rilevamento",
    skipDetectionHint:
      "Per immagini già ritagliate sulla carta: ogni immagine viene inviata come la carta stessa, quindi Ximilar non la cerca nella foto.",
    skipDetectionSlab: "Le etichette degli slab si trovano con il rilevamento, quindi potrebbero non essere lette.",
    everyCard: {
      tcg: "Ogni carta è una carta collezionabile",
      sport: "Ogni carta è una carta sportiva",
      comics: "Ogni carta è un fumetto",
      slab: "Ogni carta è uno slab gradato",
    },
    cardType: "Tipo di carta",
    sendsCategory: "Invia Category “{category}”.",
    chooseTypeFirst: "Prima scegli un tipo in “Identifica come”; Rilevamento automatico lo lascia a Ximilar.",
    frontSide: "Lato fronte",
    frontSideHint: "Le immagini mostrano il fronte (i retro inviati con “fronte e retro” vengono segnati come retro).",
    upright: "Dritte",
    uprightHint: "Nessuna carta è ruotata o capovolta. Altrimenti Ximilar raddrizza ogni carta prima di identificarla.",
    game: "Gioco",
    alphabet: "Alfabeto",
    gameNote:
      "Il gioco restringe la ricerca alle sue carte; l’alfabeto (ad es. giapponese per le stampe giapponesi) evita che le carte corrispondano alla versione in un’altra lingua.",
    gameNoAlphabet:
      "Con un gioco impostato, Ximilar non legge più l’alfabeto e assume quello latino: sceglilo per stampe in altre scritture.",
    sport: "Sport",
    sportNote: "Restringe la ricerca alle carte di quello sport.",
  },
  subcategory: {
    anyGame: "Qualsiasi gioco",
    anySport: "Qualsiasi sport",
    readFromCard: "Ximilar lo legge dalla carta",
  },
  alphabets: {
    detect: "Rileva",
    latin: "Latino",
    latinHint: "Inglese, lingue europee",
    japanese: "Giapponese",
    chinese: "Cinese",
    korean: "Coreano",
    russian: "Russo",
    thai: "Thailandese",
  },
  more: {
    label: "Altre opzioni",
    summary: "— cosa sai delle carte, fronte e retro, Magic AI, endpoint personalizzato",
  },
  bothSides: {
    label: "Identifica da fronte e retro",
    csv: "Usa la colonna dell’immagine del retro del CSV.",
    paired:
      "Le immagini chiamate <code>card_F.jpg</code> e <code>card_B.jpg</code> (o front/back) vengono abbinate per nome, altrimenti si usano immagini consecutive.",
    why: "Il retro va al riconoscimento insieme al suo fronte — aiuta con le carte sportive, il cui retro riporta giocatore, anno e numero.",
    frontOnly: "L’identificazione {type} legge solo il fronte: i retro sono tutti uguali.",
    magicAi: "Magic AI per le carte sportive",
    magicAiHint:
      "Quando una carta sportiva non è nel database di Ximilar, un modello IA la identifica dalle sue immagini. I crediti API extra si usano solo quando interviene.",
    magicAiSportOnly: "Vale solo per le carte sportive.",
    autoNote:
      "Il rilevamento automatico identifica una carta con una sola chiamata; per queste opzioni una carta sportiva viene poi inviata anche a Sports ID (una chiamata in più).",
    customEndpoint: "Endpoint personalizzato (facoltativo)",
    customEndpointHint:
      "Un endpoint di riconoscimento che Ximilar ha creato per te. Riceve la stessa richiesta di quello standard (fronte e retro se scelti sopra) e le sue risposte vengono lette come “{type}”.",
    customEndpointHintAuto:
      "Un endpoint di riconoscimento che Ximilar ha creato per te. Riceve la stessa richiesta di quello standard (fronte e retro se scelti sopra) e le sue risposte vengono lette come il tipo di carta rilevato.",
  },
  options: {
    dpiIdentification: "identificazione",
    dpiGrading: "gradazione",
    tradingCards: "carte collezionabili",
    sportsCards: "carte sportive",
    apiOnly: "solo API",
    multifeedOffHint: "consigliato per le carte",
    multifeedDefault: "Predefinito del driver",
    single: "Un’immagine per carta",
    frontBack: "Coppie fronte + retro",
  },
  openSettings: "Apri Impostazioni",
  remote: {
    label: "Continua una sessione di Cards Cloud (facoltativo)",
    placeholder: "ID o link della sessione",
    untitled: "Senza titolo",
    found: { one: "“{name}” · {count} carta", other: "“{name}” · {count} carte" },
    paste: "Incolla l’ID della sessione o il suo link dalla Ximilar App.",
    added: "{found}. Le nuove carte vengono aggiunte a questa sessione.",
    addedSkips:
      "{found}. Le nuove carte vengono aggiunte a questa sessione; le immagini che ha già (riconosciute dal nome del file) vengono saltate.",
    lookingUp: "Ricerca…",
    hint: "Aggiunge le carte a una sessione iniziata prima, ad es. su un altro computer.",
    hintSkips:
      "Aggiunge le carte a una sessione iniziata prima, ad es. su un altro computer; le immagini che ha già (riconosciute dal nome del file) vengono saltate.",
  },
  task: "Attività",
  gradeWith: "Gradazione con",
  cropWith: "Ritaglio con",
  crop: {
    folder: "Salva i ritagli in",
    choose: "Scegli la cartella in cui salvare le carte ritagliate.",
    hint: "File con il nome delle immagini della carta; un nome già usato riceve _2, _3…",
    level: "Uniforma i colori e aumenta la nitidezza",
    levelHint: "Disattivato: la carta come scansionata, solo ritagliata e raddrizzata.",
    also: "Salva anche le carte ritagliate",
    alsoHint:
      "Ogni carta ritagliata dalla sua immagine e raddrizzata, come immagini in una cartella. Una chiamata API in più per carta.",
    format: "Tipo di file",
    formats: {
      jpg: "Leggero, si apre ovunque",
      png: "Senza perdita, file più grandi",
      webp: "Come lo invia Ximilar: il più leggero",
      webpCut: "Senza perdita: nitido, file più grandi",
    },
  },
  needsAgents:
    "Attiva gli agenti IA, con “Avviare e rivedere”, nelle Impostazioni perché il tuo agente possa identificare le carte.",
  agentNote:
    "Il tuo agente IA legge ogni carta dalle sue immagini: chiedigli, ad es. in Claude, di identificare le carte di questa sessione in Cardloader.",
  agentInstructions: {
    label: "Istruzioni per l’agente IA",
    hint: "Date al tuo agente con le carte di questa sessione, dopo quelle di Impostazioni › Agenti IA.",
    placeholder: "es. 2024 Topps Chrome: distingui i refractor Wave, Lava e Shimmer dallo sfondo.",
  },
  agentHint: "Claude o un altro agente collegato tramite MCP",
  llm: {
    hint: "OpenAI, Claude o OpenRouter, con la tua chiave API",
    service: "Servizio",
    noKey: "nessuna chiave API",
    fromSettings: "{model} (dalle Impostazioni)",
    showModels: "Mostra i modelli del servizio",
    note: "{service} riceve le immagini di ogni carta tramite la sua API, con la tua chiave, e legge nome, serie, numero e anno. Ti addebita i token usati. Niente prezzi né altri candidati.",
    backHint:
      "Abbina fronte e retro di ogni carta e li invia entrambi: le carte sportive riportano numero, anno e serie sul retro. Attivo di default per le carte sportive. Più token per carta.",
    gradeNote:
      "{service} valuta ogni lato della carta e Cardloader ne calcola il voto. È una stima dalle immagini, non il voto di una società di gradazione.",
    shared: "Le attività LLM di questa sessione usano lo stesso servizio e modello.",
  },
  whatToDo: "Cosa fare",
  tasks: { identify: "Identifica", prices: "Prezzi", grade: "Gradazione", crop: "Ritaglio" },
  taskHints: {
    identify: "Nome, set e numero",
    prices: "A quanto si vende ogni carta",
    grade: "Un voto o la condizione",
    crop: "Ritagliata e raddrizzata",
  },
  needsIdentify: "Richiede Identifica",
  keepOne: "Una sessione fa almeno una di queste attività.",
  identifyLocked: "Questa sessione ha delle carte: continua a identificarle, o continua a non farlo.",
  priceWith: "Prezzi con",
  priceEngines: {
    ximilar: "Statistiche prezzi Ximilar",
    ebay: "Inserzioni eBay",
    agent: "Agente IA (MCP)",
    ebay_local: "Inserzioni eBay + modello locale",
    ebay_agent: "Inserzioni eBay + agente IA (MCP)",
  },
  priceHints: {
    ximilar: "Arrivano con l’identificazione di Ximilar",
    ebay: "La mediana delle inserzioni attive della carta",
    agent: "Claude o un altro agente collegato tramite MCP",
    ebay_local: "Il modello locale tiene le inserzioni che sono la carta",
    ebay_agent: "Il tuo agente controlla le inserzioni e le loro foto",
  },
  priceNotes: {
    ximilar: "I prezzi di mercato di Ximilar arrivano con ogni identificazione, senza costi aggiuntivi.",
    ebay: "Una volta identificata una carta, Cardloader cerca le sue inserzioni eBay attive a prezzo fisso con il tuo keyset eBay e ne prende la mediana come prezzo. Le inserzioni restano sulla carta.",
    agent:
      "Il tuo agente IA dà un prezzo a ogni carta una volta identificata: chiedigli, ad es. in Claude, di dare un prezzo alle carte di questa sessione in Cardloader.",
    ebay_local:
      "Una volta identificata una carta, Cardloader cerca le sue inserzioni eBay attive a prezzo fisso con il tuo keyset eBay. Il modello locale legge i titoli e tiene quelle che sono questa carta (la stessa carta, variante e voto; niente lotti), e la loro mediana diventa il prezzo. Le inserzioni restano sulla carta, quelle scartate in grigio.",
    ebay_agent:
      "Una volta identificata una carta, Cardloader cerca le sue inserzioni eBay attive a prezzo fisso con il tuo keyset eBay e le passa al tuo agente IA, con le loro foto e quelle della carta. L’agente tiene le inserzioni che sono questa carta e la loro mediana diventa il prezzo: chiedigli, ad es. in Claude, di dare un prezzo alle carte di questa sessione in Cardloader.",
  },
  needsEbay:
    "Aggiungi il tuo keyset eBay nelle Impostazioni perché Cardloader possa cercare i prezzi nelle inserzioni eBay.",
  needsAgentsPrices:
    "Attiva gli agenti IA, con “Avviare e rivedere”, nelle Impostazioni perché il tuo agente possa dare un prezzo alle carte.",
  needsAgentsGrade:
    "Attiva gli agenti IA, con “Avviare e rivedere”, nelle Impostazioni perché il tuo agente possa gradare le carte.",
  needsAgentsCrop:
    "Attiva gli agenti IA, con “Avviare e rivedere”, nelle Impostazioni perché il tuo agente possa ritagliare le carte.",
  agentGradeNote:
    "Il tuo agente IA valuta ogni lato della carta e Cardloader ne calcola il voto: chiedigli, ad es. in Claude, di gradare le carte di questa sessione in Cardloader. È una stima dalle immagini, non il voto di una società di gradazione.",
  gradeWhat: "Tipo di gradazione",
  sameModel: "Lo stesso modello identifica le carte.",
  cropNotes: {
    ximilar: "Ximilar ritaglia ogni carta dalla sua scansione e la raddrizza: una chiamata API in più per carta.",
    local:
      "Il modello su questo computer trova gli angoli di ogni carta e Cardloader la ritaglia e la raddrizza. Nessuna chiamata API; la precisione del ritaglio dipende dal modello.",
    agent:
      "Il tuo agente IA trova gli angoli di ogni carta e Cardloader la ritaglia e la raddrizza: chiedigli, ad es. in Claude, di ritagliare le carte di questa sessione in Cardloader.",
    llm: "{service} trova gli angoli di ogni carta e Cardloader la ritaglia e la raddrizza. La precisione del ritaglio dipende dal modello.",
  },
  missing: {
    csv: "Scegli il file CSV da importare.",
    csvUnreadable: "Impossibile leggere il file CSV.",
  },
};
export default messages;
